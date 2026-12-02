//! Read and change one item of a document by its ID, so that people and
//! agents never edit the JSON or YAML of a document by hand.
//!
//! - [`show`] gives an item with the items it links to and the items that
//!   link to it.
//! - [`list`] gives one line for each item, with filters.
//! - [`add`] adds an item and gives it the next free ID (specification
//!   section 6: software assigns IDs).
//! - [`set`] changes fields of an item. `id` and `type` never change.
//! - [`supersede`] replaces an item whose meaning changes: it removes the old
//!   item and adds a new one with a `supersedes` ref to it (specification
//!   section 6, rule 5).
//!
//! The functions that change a document change it only if the result has no
//! problem: they check the whole document with [`crate::check`] and return the
//! problems otherwise. They do not make a next version of a final document;
//! the caller does that (see [`crate::markdown::next_version_at`]).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{assign_ids, check, Problem};

/// An item that links to the shown item, or that the shown item links to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// The ID of the other item.
    pub id: String,
    /// The relation: the `rel` of the ref, or `target` for a critique whose
    /// target is the shown item.
    pub rel: String,
    /// The type of the other item, if it is in the document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub item_type: Option<String>,
    /// The status of the other item, if it is in the document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The text of the other item, if it is in the document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The artifact of a ref to another artifact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact: Option<String>,
    /// The version of that artifact, if the ref names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
}

/// An item with its links, from [`show`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    /// The item, as it is in the document.
    pub item: Value,
    /// The items it links to, in the order of its refs.
    pub links_to: Vec<Link>,
    /// The items of the document that link to it, in document order.
    pub linked_from: Vec<Link>,
}

fn items(doc: &Value) -> &[Value] {
    doc.get("items")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn find<'a>(doc: &'a Value, id: &str) -> Option<&'a Value> {
    items(doc).iter().find(|i| str_of(i, "id") == Some(id))
}

fn no_item(id: &str) -> Problem {
    Problem::new("/items", format!("the document has no item {id}"))
}

fn link(doc: &Value, id: &str, rel: &str, r: Option<&Value>) -> Link {
    let artifact = r.and_then(|r| local_artifact(doc, r));
    let other = artifact.is_none().then(|| find(doc, id)).flatten();
    Link {
        id: id.to_string(),
        rel: rel.to_string(),
        item_type: other.and_then(|o| str_of(o, "type")).map(str::to_string),
        status: other.and_then(|o| str_of(o, "status")).map(str::to_string),
        text: other.and_then(|o| str_of(o, "text")).map(str::to_string),
        artifact: artifact.map(str::to_string),
        version: artifact
            .and(r)
            .and_then(|r| r.get("version"))
            .and_then(Value::as_u64),
    }
}

/// The artifact of a ref that points out of this document, or `None` for a
/// ref into the document itself: one with no `artifact`, or with the
/// document's own ID and no other version.
pub(crate) fn local_artifact<'a>(doc: &Value, r: &'a Value) -> Option<&'a str> {
    let artifact = str_of(r, "artifact")?;
    let same_id = Some(artifact) == str_of(doc, "id");
    let version = r.get("version");
    let same_version = version.is_none() || version == doc.get("version");
    (!(same_id && same_version)).then_some(artifact)
}

/// True if the ref points to the item `id` of this document with the
/// relation `rel`. A ref with no `rel` has the relation `relates_to`.
pub fn ref_is(doc: &Value, r: &Value, rel: &str, id: &str) -> bool {
    str_of(r, "item") == Some(id)
        && str_of(r, "rel").unwrap_or("relates_to") == rel
        && local_artifact(doc, r).is_none()
}

/// The item with the ID, the items it links to, and the items of the
/// document that link to it: by a ref, or as the target of a critique.
pub fn show(doc: &Value, id: &str) -> Result<Shown, Problem> {
    let item = find(doc, id).ok_or_else(|| no_item(id))?.clone();
    let mut links_to = Vec::new();
    for r in item
        .get("refs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(target) = str_of(r, "item") {
            let rel = str_of(r, "rel").unwrap_or("relates_to");
            links_to.push(link(doc, target, rel, Some(r)));
        }
    }
    if let Some(t) = item.get("target") {
        if let Some(target) = str_of(t, "item") {
            links_to.push(link(doc, target, "target", Some(t)));
        }
    }
    let mut linked_from = Vec::new();
    for other in items(doc) {
        let Some(other_id) = str_of(other, "id") else {
            continue;
        };
        for r in other
            .get("refs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if str_of(r, "item") == Some(id) && local_artifact(doc, r).is_none() {
                let rel = str_of(r, "rel").unwrap_or("relates_to");
                linked_from.push(link(doc, other_id, rel, None));
            }
        }
        if let Some(t) = other.get("target") {
            if str_of(t, "item") == Some(id) && local_artifact(doc, t).is_none() {
                linked_from.push(link(doc, other_id, "target", None));
            }
        }
    }
    Ok(Shown {
        item,
        links_to,
        linked_from,
    })
}

/// Filters for [`list`]. An empty filter lets every item through.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Item types, such as `open_question`.
    pub types: Vec<String>,
    /// Item statuses: `proposed`, `accepted` or `rejected`.
    pub statuses: Vec<String>,
    /// Only the open questions and critiques that are not settled, and that
    /// no accepted item resolves. A question is settled when it is accepted
    /// and has an answer that is not blank, and a critique when its
    /// resolution has an outcome other than `open`, as in compaction
    /// (specification section 8.3). Rejected items are never open.
    pub open: bool,
}

/// The items that pass the filter, in document order.
pub fn list<'a>(doc: &'a Value, filter: &Filter) -> Vec<&'a Value> {
    let resolved = |id: &str| {
        items(doc).iter().any(|o| {
            str_of(o, "status") == Some("accepted")
                && o.get("refs")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .any(|r| {
                        str_of(r, "item") == Some(id)
                            && str_of(r, "rel") == Some("resolves")
                            && local_artifact(doc, r).is_none()
                    })
        })
    };
    let is_open = |i: &Value| {
        let id = str_of(i, "id").unwrap_or_default();
        if str_of(i, "status") == Some("rejected") || resolved(id) {
            return false;
        }
        match str_of(i, "type") {
            Some("open_question") => {
                str_of(i, "status") != Some("accepted")
                    || str_of(i, "answer").is_none_or(|a| a.trim().is_empty())
            }
            Some("critique") => i
                .get("resolution")
                .and_then(|r| str_of(r, "outcome"))
                .is_none_or(|o| o.is_empty() || o == "open"),
            _ => false,
        }
    };
    let pass = |list: &[String], v: Option<&str>| {
        list.is_empty() || v.is_some_and(|v| list.iter().any(|x| x == v))
    };
    items(doc)
        .iter()
        .filter(|i| pass(&filter.types, str_of(i, "type")))
        .filter(|i| pass(&filter.statuses, str_of(i, "status")))
        .filter(|i| !filter.open || is_open(i))
        .collect()
}

/// Runs a change on a copy of the document, and keeps the copy only if it
/// has no problem.
fn apply<T>(
    doc: &mut Value,
    change: impl FnOnce(&mut Value) -> Result<T, Vec<Problem>>,
) -> Result<T, Vec<Problem>> {
    let mut copy = doc.clone();
    let out = change(&mut copy)?;
    let problems = check(&copy);
    if !problems.is_empty() {
        return Err(problems);
    }
    *doc = copy;
    Ok(out)
}

fn items_mut(doc: &mut Value) -> Result<&mut Vec<Value>, Vec<Problem>> {
    let obj = doc
        .as_object_mut()
        .ok_or_else(|| vec![Problem::new("", "the document is not an object")])?;
    match obj
        .entry("items")
        .or_insert_with(|| Value::Array(Vec::new()))
    {
        Value::Array(a) => Ok(a),
        _ => Err(vec![Problem::new("/items", "items is not a list")]),
    }
}

fn as_item(item: Value) -> Result<Map<String, Value>, Vec<Problem>> {
    match item {
        Value::Object(m) => Ok(m),
        _ => Err(vec![Problem::new("", "the item is not an object")]),
    }
}

/// Adds the item at the end of the document and gives it the next free ID of
/// its type. An `id` in the item is replaced. Returns the new ID.
///
/// ```
/// use serde_json::json;
/// let mut doc = json!({
///     "$schema": "https://openskopos.org/schema/artifact/0.3.json",
///     "id": "pa_7Hk2mQ9xR4tV8wZ1", "version": 1, "kind": "spec", "title": "T",
///     "status": "draft", "created_at": "2026-11-05T09:00:00Z", "items": []
/// });
/// let id = skopos_core::edit::add(&mut doc, json!(
///     {"type": "requirement", "text": "Block the plan change.", "status": "accepted"})).unwrap();
/// assert_eq!(id, "FR1");
/// ```
pub fn add(doc: &mut Value, item: Value) -> Result<String, Vec<Problem>> {
    let mut item = as_item(item)?;
    item.remove("id");
    apply(doc, |d| {
        let list = items_mut(d)?;
        list.push(Value::Object(item));
        let index = list.len() - 1;
        let report = assign_ids(d)?;
        report
            .assigned
            .iter()
            .find(|a| a.index == index)
            .map(|a| a.id.clone())
            .ok_or_else(|| vec![Problem::new("/items", "the item got no ID")])
    })
}

/// Changes fields of the item with the ID. Each field of `fields` replaces
/// the field of the item; a `null` value removes it. `id` and `type` cannot
/// change: to change the meaning of an item, use [`supersede`].
pub fn set(doc: &mut Value, id: &str, fields: &Map<String, Value>) -> Result<(), Vec<Problem>> {
    for key in ["id", "type"] {
        if fields.contains_key(key) {
            return Err(vec![Problem::new(
                "",
                format!("the {key} of an item cannot change. To change what an item means, supersede it"),
            )]);
        }
    }
    apply(doc, |d| {
        let item = items_mut(d)?
            .iter_mut()
            .find(|i| str_of(i, "id") == Some(id))
            .and_then(Value::as_object_mut)
            .ok_or_else(|| vec![no_item(id)])?;
        for (k, v) in fields {
            if v.is_null() {
                item.remove(k);
            } else {
                item.insert(k.clone(), v.clone());
            }
        }
        Ok(())
    })
}

/// Replaces the item with the ID: removes it, and adds `new` with a
/// `supersedes` ref to it and the next free ID. `new` has the type of the
/// old item unless it names a type. Refs of other items to the old item stay:
/// they show what the team linked before. Returns the new ID.
pub fn supersede(doc: &mut Value, id: &str, new: Value) -> Result<String, Vec<Problem>> {
    let mut new = as_item(new)?;
    let old = find(doc, id).ok_or_else(|| vec![no_item(id)])?.clone();
    new.remove("id");
    if !new.contains_key("type") {
        if let Some(t) = old.get("type") {
            new.insert("type".into(), t.clone());
        }
    }
    let refs = new
        .entry("refs")
        .or_insert_with(|| Value::Array(Vec::new()));
    match refs {
        Value::Array(list) => {
            let sup = serde_json::json!({"item": id, "rel": "supersedes"});
            if !list.contains(&sup) {
                list.push(sup);
            }
        }
        _ => return Err(vec![Problem::new("", "refs is not a list")]),
    }
    apply(doc, |d| {
        let list = items_mut(d)?;
        let at = list
            .iter()
            .position(|i| str_of(i, "id") == Some(id))
            .ok_or_else(|| vec![no_item(id)])?;
        // Record the old ID in id_counters first, so that the new item can
        // never get the ID that it replaces.
        assign_ids(d)?;
        let list = items_mut(d)?;
        list[at] = Value::Object(new);
        let report = assign_ids(d)?;
        report
            .assigned
            .iter()
            .find(|a| a.index == at)
            .map(|a| a.id.clone())
            .ok_or_else(|| vec![Problem::new("/items", "the item got no ID")])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn supersede_never_gives_the_new_item_the_old_id() {
        // No id_counters: the old ID is still never used again.
        let mut doc = json!({
            "$schema": "https://openskopos.org/schema/artifact/0.3.json",
            "id": "pa_7Hk2mQ9xR4tV8wZ1", "version": 1, "kind": "spec", "title": "T",
            "status": "draft", "created_at": "2026-11-05T09:00:00Z",
            "items": [{"id": "FR1", "type": "requirement", "text": "Old.", "status": "accepted"}]
        });
        let new = supersede(
            &mut doc,
            "FR1",
            json!({"text": "New.", "status": "accepted"}),
        )
        .unwrap();
        assert_eq!(new, "FR2");
        assert_eq!(
            doc["items"][0]["refs"],
            json!([{"item": "FR1", "rel": "supersedes"}])
        );
        let next = add(
            &mut doc,
            json!({"type": "requirement", "text": "More.", "status": "proposed"}),
        );
        assert_eq!(next.unwrap(), "FR3");
    }
}
