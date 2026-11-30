//! Document, participant, and item ID assignment (specification sections 3.1, 6, and 7).

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::model::ItemType;
use crate::{pointer, whole_number, Problem};

/// Reads an item ID such as `CR12` into its type and number.
///
/// Returns `None` if the ID does not have the form of specification section
/// 6: a known prefix and a positive integer with no leading zero.
pub fn parse_item_id(id: &str) -> Option<(ItemType, u64)> {
    let split = id.find(|c: char| c.is_ascii_digit())?;
    let (prefix, number) = id.split_at(split);
    if number.starts_with('0') || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((ItemType::from_prefix(prefix)?, number.parse().ok()?))
}

/// Reads a participant ID such as `P12` into its positive number.
///
/// Returns `None` if the ID does not have the form `P<positive integer>` with
/// no leading zero.
pub fn parse_participant_id(id: &str) -> Option<u64> {
    let number = id.strip_prefix('P')?;
    if number.is_empty() || number.starts_with('0') || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

/// An ID that [`assign_ids`] or [`assign_ids_with`] gave to an item or participant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignedId {
    /// The position of the entry in `items` (or `participants`).
    pub index: usize,
    /// The new ID.
    pub id: String,
}

/// What [`assign_ids`] or [`assign_ids_with`] changed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdReport {
    /// The new document `id`, if it was missing and an artifact ID generator was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
    /// The new participant IDs, in the order of `participants`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub participants: Vec<AssignedId>,
    /// True if any participant name in `decider`, `owner`, `proposed_by`,
    /// `decided_by`, `approver`, or `evidence[].speaker` was resolved to a
    /// `P<n>` ID.
    #[serde(default)]
    pub participant_refs_changed: bool,
    /// The new item IDs, in the order of `items`.
    pub assigned: Vec<AssignedId>,
    /// True if `id_counters` changed.
    pub counters_changed: bool,
}

impl IdReport {
    /// True if the document changed.
    pub fn changed(&self) -> bool {
        self.artifact_id.is_some()
            || !self.participants.is_empty()
            || self.participant_refs_changed
            || self.counters_changed
            || !self.assigned.is_empty()
    }
}

fn is_missing_id(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(_) => false,
    }
}

/// Gives an ID to each participant and item that has none, resolves unambiguous
/// participant names in participant-ID fields, and updates `id_counters`.
///
/// Does not assign the document's `id` because `skopos-core` stays pure and
/// does not generate random IDs on its own. Use [`assign_ids_with`] when you
/// also want a missing document `id` assigned.
///
/// Never overwrites an existing non-empty ID, even if that ID is invalid
/// ([`crate::check`] reports invalid IDs). If any entry is malformed or an item
/// needing an ID has no known `type`, returns the problems and leaves `doc`
/// untouched.
pub fn assign_ids(doc: &mut Value) -> Result<IdReport, Vec<Problem>> {
    assign_ids_inner(doc, None)
}

/// Like [`assign_ids`], and also calls `new_artifact_id` when the document's
/// `id` is absent, `null`, or empty (or whitespace-only).
///
/// Never overwrites an existing non-empty document `id`, participant `id`, or
/// item `id`. If the document has a `previous_version` parent with a non-empty
/// `artifact` ID, that artifact ID is used instead of generating a new random
/// one so a next version never splits from its chain.
pub fn assign_ids_with(
    doc: &mut Value,
    new_artifact_id: &mut dyn FnMut() -> String,
) -> Result<IdReport, Vec<Problem>> {
    assign_ids_inner(doc, Some(new_artifact_id))
}

fn assign_ids_inner(
    doc: &mut Value,
    new_artifact_id: Option<&mut dyn FnMut() -> String>,
) -> Result<IdReport, Vec<Problem>> {
    let Some(obj) = doc.as_object() else {
        return Err(vec![Problem::new("", "the document is not an object")]);
    };

    let mut problems = vec![];

    // 1. Check whether document `id` is missing; defer generating a new random
    // ID until after all validations pass so stateful generators are not called
    // on invalid documents.
    let mut needs_artifact_id = false;
    let mut prev_artifact_id: Option<String> = None;
    if new_artifact_id.is_some() && is_missing_id(obj.get("id")) {
        needs_artifact_id = true;
        // If this document has a `previous_version` parent with an artifact ID,
        // reuse that artifact ID so we never accidentally fork an artifact chain.
        prev_artifact_id = obj
            .get("parents")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|p| p.get("rel").and_then(Value::as_str) == Some("previous_version"))
            .and_then(|p| p.get("artifact"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string);
    }

    // 2. Participant IDs (`P1`, `P2`, ...).
    let mut highest_participant: u64 = 0;
    let mut new_participants: Vec<usize> = vec![];
    // Existing participant IDs referenced anywhere in the document also raise
    // `highest_participant` so an older removed participant's ID is never reused.
    if let Some(d) = obj
        .get("decider")
        .and_then(Value::as_str)
        .and_then(parse_participant_id)
    {
        highest_participant = highest_participant.max(d);
    }
    if let Some(Value::Array(items)) = obj.get("items") {
        for item in items {
            let Some(m) = item.as_object() else { continue };
            for key in ["proposed_by", "decided_by", "owner", "approver"] {
                if let Some(n) = m
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(parse_participant_id)
                {
                    highest_participant = highest_participant.max(n);
                }
            }
            if let Some(n) = m
                .get("resolution")
                .and_then(|r| r.get("decided_by"))
                .and_then(Value::as_str)
                .and_then(parse_participant_id)
            {
                highest_participant = highest_participant.max(n);
            }
            if let Some(Value::Array(ev)) = m.get("evidence") {
                for e in ev {
                    if let Some(n) = e
                        .get("speaker")
                        .and_then(Value::as_str)
                        .and_then(parse_participant_id)
                    {
                        highest_participant = highest_participant.max(n);
                    }
                }
            }
        }
    }

    match obj.get("participants") {
        None => {}
        Some(Value::Array(list)) => {
            for (i, p) in list.iter().enumerate() {
                let at = pointer("/participants", i);
                let Some(map) = p.as_object() else {
                    problems.push(Problem::new(at, "the participant is not an object"));
                    continue;
                };
                if is_missing_id(map.get("id")) {
                    new_participants.push(i);
                } else if let Some(n) = map
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(parse_participant_id)
                {
                    highest_participant = highest_participant.max(n);
                }
            }
        }
        Some(_) => {
            problems.push(Problem::new("/participants", "participants is not a list"));
        }
    }

    // 3. Item IDs and `id_counters`.
    let items_slice = match obj.get("items") {
        None => None,
        Some(Value::Array(items)) => Some(items.as_slice()),
        Some(_) => {
            problems.push(Problem::new("/items", "items is not a list"));
            None
        }
    };

    let mut counters: BTreeMap<&'static str, u64> = BTreeMap::new();
    let mut new_items: Vec<(usize, ItemType)> = vec![];
    for (i, item) in items_slice.unwrap_or(&[]).iter().enumerate() {
        let at = pointer("/items", i);
        let Some(item) = item.as_object() else {
            problems.push(Problem::new(at, "the item is not an object"));
            continue;
        };
        if !is_missing_id(item.get("id")) {
            if let Some((t, n)) = item
                .get("id")
                .and_then(Value::as_str)
                .and_then(parse_item_id)
            {
                let c = counters.entry(t.prefix()).or_insert(0);
                *c = (*c).max(n);
            }
            continue;
        }
        match item
            .get("type")
            .and_then(Value::as_str)
            .map(str::parse::<ItemType>)
        {
            Some(Ok(t)) => new_items.push((i, t)),
            _ => problems.push(Problem::new(
                pointer(&at, "type"),
                "the item has no ID and no known type, so it cannot get an ID",
            )),
        }
    }

    let old_counters = match obj.get("id_counters") {
        None => None,
        Some(Value::Object(map)) => Some(map),
        Some(_) => {
            problems.push(Problem::new("/id_counters", "id_counters is not an object"));
            None
        }
    };
    for (prefix, value) in old_counters.into_iter().flatten() {
        let Some(t) = ItemType::from_prefix(prefix) else {
            continue;
        };
        match whole_number(value) {
            Some(v) => {
                let c = counters.entry(t.prefix()).or_insert(0);
                *c = (*c).max(v);
            }
            None => problems.push(Problem::new(
                pointer("/id_counters", prefix),
                "the counter is not a whole number of 0 or more",
            )),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    // Generate the missing document ID only now that validation passed.
    let artifact_id: Option<String> = if needs_artifact_id {
        let candidate = match prev_artifact_id {
            Some(prev) => prev,
            None => new_artifact_id.expect("checked above")(),
        };
        if candidate.trim().is_empty() {
            return Err(vec![Problem::new(
                "/id",
                "could not generate a document ID",
            )]);
        }
        Some(candidate)
    } else {
        None
    };

    // Compute new participant IDs.
    let mut participants = vec![];
    for i in new_participants {
        let Some(next) = highest_participant.checked_add(1) else {
            return Err(vec![Problem::new(
                pointer("/participants", i),
                "the participant ID counter is too large",
            )]);
        };
        highest_participant = next;
        participants.push(AssignedId {
            index: i,
            id: format!("P{next}"),
        });
    }

    // Compute new item IDs.
    let mut assigned = vec![];
    for (i, t) in new_items {
        let c = counters.entry(t.prefix()).or_insert(0);
        let Some(next) = c.checked_add(1) else {
            return Err(vec![Problem::new(
                pointer("/id_counters", t.prefix()),
                "the counter is too large",
            )]);
        };
        *c = next;
        assigned.push(AssignedId {
            index: i,
            id: format!("{}{next}", t.prefix()),
        });
    }

    // Keep each counter that is there, raised if needed, and add a counter
    // for each other prefix that is in use.
    let mut new_counters: Map<String, Value> = old_counters.cloned().unwrap_or_default();
    for t in ItemType::ALL {
        if let Some(&c) = counters.get(t.prefix()) {
            // Write a counter only if it is new or its number changes, so
            // that a counter such as 3.0 stays as it is.
            let old = new_counters.get(t.prefix()).and_then(whole_number);
            if (c > 0 || old.is_some()) && old != Some(c) {
                new_counters.insert(t.prefix().to_string(), Value::from(c));
            }
        }
    }
    let counters_changed = match old_counters {
        Some(old) => *old != new_counters,
        None => !new_counters.is_empty(),
    };

    // Apply all mutations atomically now that validation succeeded.
    let obj = doc.as_object_mut().expect("checked above");
    if let Some(ref id) = artifact_id {
        obj.insert("id".to_string(), Value::String(id.clone()));
    }
    if !participants.is_empty() {
        if let Some(Value::Array(list)) = obj.get_mut("participants") {
            for a in &participants {
                if let Some(p) = list[a.index].as_object_mut() {
                    p.insert("id".to_string(), Value::String(a.id.clone()));
                }
            }
        }
    }
    // Resolve unambiguous participant names written in participant-ID fields
    // (such as `decider: Mateo` or `owner: Mateo`) when a name maps uniquely
    // to one participant that has an ID.
    let names_resolved = resolve_participant_names(obj);
    if counters_changed {
        obj.insert("id_counters".to_string(), Value::Object(new_counters));
    }
    if !assigned.is_empty() {
        let items = obj
            .get_mut("items")
            .and_then(Value::as_array_mut)
            .expect("checked above");
        for a in &assigned {
            if let Some(item) = items[a.index].as_object_mut() {
                item.insert("id".to_string(), Value::String(a.id.clone()));
            }
        }
    }
    Ok(IdReport {
        artifact_id,
        participants,
        participant_refs_changed: names_resolved,
        assigned,
        counters_changed,
    })
}

/// Replaces participant display names with their assigned `P<n>` IDs in
/// participant-ID fields, only when a name matches exactly one participant
/// (case-insensitive, trimmed) and the field is not already a `P<n>` ID.
/// Returns `true` if any field was updated.
fn resolve_participant_names(obj: &mut Map<String, Value>) -> bool {
    let mut name_to_id: HashMap<String, Option<String>> = HashMap::new();
    for p in obj
        .get("participants")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(id) = p
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(name) = p.get("name").and_then(Value::as_str) else {
            continue;
        };
        let key = name.trim().to_lowercase();
        if key.is_empty() {
            continue;
        }
        name_to_id
            .entry(key)
            .and_modify(|slot| *slot = None)
            .or_insert_with(|| Some(id.to_string()));
    }
    let unique: HashMap<String, String> = name_to_id
        .into_iter()
        .filter_map(|(k, v)| Some((k, v?)))
        .collect();
    if unique.is_empty() {
        return false;
    }

    let lookup = |v: &Value| -> Option<String> {
        let s = v.as_str()?;
        if parse_participant_id(s).is_some() {
            return None;
        }
        unique.get(&s.trim().to_lowercase()).cloned()
    };

    let mut changed = false;
    if let Some(new_id) = obj.get("decider").and_then(lookup) {
        obj.insert("decider".to_string(), Value::String(new_id));
        changed = true;
    }
    if let Some(Value::Array(items)) = obj.get_mut("items") {
        for item in items {
            let Some(m) = item.as_object_mut() else {
                continue;
            };
            for field in ["proposed_by", "decided_by", "owner", "approver"] {
                if let Some(new_id) = m.get(field).and_then(lookup) {
                    m.insert(field.to_string(), Value::String(new_id));
                    changed = true;
                }
            }
            if let Some(res) = m.get_mut("resolution").and_then(Value::as_object_mut) {
                if let Some(new_id) = res.get("decided_by").and_then(lookup) {
                    res.insert("decided_by".to_string(), Value::String(new_id));
                    changed = true;
                }
            }
            if let Some(Value::Array(ev)) = m.get_mut("evidence") {
                for e in ev {
                    if let Some(eobj) = e.as_object_mut() {
                        if let Some(new_id) = eobj.get("speaker").and_then(lookup) {
                            eobj.insert("speaker".to_string(), Value::String(new_id));
                            changed = true;
                        }
                    }
                }
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_item_ids() {
        assert_eq!(parse_item_id("CR12"), Some((ItemType::Critique, 12)));
        assert_eq!(parse_item_id("ST1"), Some((ItemType::Story, 1)));
        assert_eq!(parse_item_id("S1"), Some((ItemType::SuccessSignal, 1)));
        assert_eq!(parse_item_id("G01"), None);
        assert_eq!(parse_item_id("G0"), None);
        assert_eq!(parse_item_id("X1"), None);
        assert_eq!(parse_item_id("G"), None);
        assert_eq!(parse_item_id("G1a"), None);
        assert_eq!(parse_item_id("g1"), None);
    }

    #[test]
    fn parses_participant_ids() {
        assert_eq!(parse_participant_id("P1"), Some(1));
        assert_eq!(parse_participant_id("P42"), Some(42));
        assert_eq!(parse_participant_id("P0"), None);
        assert_eq!(parse_participant_id("P01"), None);
        assert_eq!(parse_participant_id("P"), None);
        assert_eq!(parse_participant_id("p1"), None);
        assert_eq!(parse_participant_id("Priya"), None);
    }

    #[test]
    fn assigns_ids_after_the_counter_and_the_highest_id() {
        let mut doc = json!({
            "id_counters": {"FR": 4, "C": 1},
            "items": [
                {"id": "FR2", "type": "requirement"},
                {"type": "requirement"},
                {"id": "C3", "type": "constraint"},
                {"id": null, "type": "constraint"},
                {"id": "", "type": "goal"},
                {"type": "requirement"}
            ]
        });
        let report = assign_ids(&mut doc).unwrap();
        let ids: Vec<_> = report
            .assigned
            .iter()
            .map(|a| (a.index, a.id.as_str()))
            .collect();
        assert_eq!(ids, [(1, "FR5"), (3, "C4"), (4, "G1"), (5, "FR6")]);
        assert!(report.counters_changed);
        assert_eq!(doc["id_counters"], json!({"FR": 6, "C": 4, "G": 1}));
        assert_eq!(doc["items"][1]["id"], "FR5");
        assert_eq!(doc["items"][5]["id"], "FR6");
    }

    #[test]
    fn assigns_document_id_and_participant_ids_and_resolves_unique_names() {
        let mut doc = json!({
            "version": 1,
            "kind": "intent",
            "title": "Downgrades",
            "status": "draft",
            "participants": [
                {"name": "Mateo", "kind": "human"},
                {"name": "Priya", "kind": "human"}
            ],
            "decider": "Mateo",
            "items": [
                {"type": "goal", "text": "No lockouts.", "status": "accepted"},
                {"type": "constraint", "text": "Ask first.", "status": "accepted",
                 "modality": "ask_first", "approver": "Priya"},
                {"type": "open_question", "text": "Guests?", "status": "proposed", "owner": "Mateo",
                 "evidence": [{"kind": "discussion", "text": "Mateo asked.", "speaker": "Mateo"}]}
            ]
        });
        let report = assign_ids_with(&mut doc, &mut || "pa_generated123456".into()).unwrap();
        assert_eq!(report.artifact_id.as_deref(), Some("pa_generated123456"));
        assert_eq!(doc["id"], "pa_generated123456");
        assert_eq!(
            report.participants,
            [
                AssignedId {
                    index: 0,
                    id: "P1".into()
                },
                AssignedId {
                    index: 1,
                    id: "P2".into()
                }
            ]
        );
        assert_eq!(doc["participants"][0]["id"], "P1");
        assert_eq!(doc["participants"][1]["id"], "P2");
        assert_eq!(doc["decider"], "P1");
        assert_eq!(doc["items"][1]["approver"], "P2");
        assert_eq!(doc["items"][2]["owner"], "P1");
        assert_eq!(doc["items"][2]["evidence"][0]["speaker"], "P1");
        assert_eq!(doc["items"][0]["id"], "G1");
        assert_eq!(doc["items"][1]["id"], "C1");
        assert_eq!(doc["items"][2]["id"], "Q1");
    }

    #[test]
    fn never_overwrites_existing_ids_or_ambiguous_participant_names() {
        // Existing document ID (even invalid) and existing participant IDs stay untouched.
        let mut doc = json!({
            "id": "bad_id",
            "participants": [
                {"id": "P3", "name": "Alex", "kind": "human"},
                {"name": "Alex", "kind": "ai"},
                {"name": "Priya", "kind": "human"}
            ],
            "decider": "Alex",
            "items": [
                {"id": "G1", "type": "goal", "owner": "P5"},
                {"type": "constraint", "modality": "ask_first", "approver": "Tech lead"}
            ]
        });
        let report = assign_ids_with(&mut doc, &mut || unreachable!("id already set")).unwrap();
        assert_eq!(report.artifact_id, None);
        assert_eq!(doc["id"], "bad_id");
        // Highest referenced participant ID is P5 (in owner), so new participants start at P6.
        assert_eq!(doc["participants"][0]["id"], "P3");
        assert_eq!(doc["participants"][1]["id"], "P6");
        assert_eq!(doc["participants"][2]["id"], "P7");
        // "Alex" is ambiguous (two participants named Alex) and "Tech lead" is a role:
        // neither is touched.
        assert_eq!(doc["decider"], "Alex");
        assert_eq!(doc["items"][1]["approver"], "Tech lead");
    }

    #[test]
    fn missing_document_id_reuses_previous_version_artifact_id() {
        let mut doc = json!({
            "version": 2,
            "parents": [
                {"rel": "previous_version", "artifact": "pa_existing0000001", "version": 1}
            ],
            "items": []
        });
        let report = assign_ids_with(&mut doc, &mut || {
            unreachable!("must reuse previous_version")
        })
        .unwrap();
        assert_eq!(report.artifact_id.as_deref(), Some("pa_existing0000001"));
        assert_eq!(doc["id"], "pa_existing0000001");
    }

    #[test]
    fn changes_nothing_when_every_item_has_an_id() {
        let mut doc = json!({
            "id": "pa_1234567890abcdef",
            "id_counters": {"G": 3},
            "items": [{"id": "G2", "type": "goal"}]
        });
        let before = doc.clone();
        let report = assign_ids_with(&mut doc, &mut || unreachable!()).unwrap();
        assert!(!report.changed());
        assert_eq!(doc, before);
    }

    #[test]
    fn raises_a_counter_below_the_highest_id() {
        let mut doc = json!({"items": [{"id": "G2", "type": "goal"}]});
        let report = assign_ids(&mut doc).unwrap();
        assert!(report.assigned.is_empty());
        assert!(report.counters_changed);
        assert_eq!(doc["id_counters"], json!({"G": 2}));
    }

    #[test]
    fn rejects_an_item_with_no_known_type_without_mutating_anything() {
        let mut doc = json!({
            "participants": [{"name": "Mateo", "kind": "human"}],
            "items": [{"type": "wish"}, {"text": "x"}, {"type": "goal"}]
        });
        let before = doc.clone();
        let mut calls = 0usize;
        let problems = assign_ids_with(&mut doc, &mut || {
            calls += 1;
            "pa_shouldnotwrite1".into()
        })
        .unwrap_err();
        let paths: Vec<_> = problems.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(paths, ["/items/0/type", "/items/1/type"]);
        assert_eq!(
            calls, 0,
            "generator must not be called when validation fails"
        );
        assert_eq!(doc, before);
    }

    #[test]
    fn reads_whole_number_floats_as_counters() {
        let mut doc = json!({
            "id_counters": {"G": 3.0},
            "items": [{"id": "G2", "type": "goal"}, {"type": "goal"}]
        });
        let report = assign_ids(&mut doc).unwrap();
        assert_eq!(report.assigned[0].id, "G4");
        assert_eq!(doc["id_counters"], json!({"G": 4}));

        let mut doc = json!({"id_counters": {"G": 3.0}, "items": [{"id": "G2", "type": "goal"}]});
        assert!(!assign_ids(&mut doc).unwrap().changed());
        assert_eq!(doc["id_counters"], json!({"G": 3.0}));
    }

    #[test]
    fn keeps_a_document_with_no_items_unchanged() {
        let mut doc = json!({"items": []});
        assert!(!assign_ids(&mut doc).unwrap().changed());
        assert_eq!(doc, json!({"items": []}));
    }
}
