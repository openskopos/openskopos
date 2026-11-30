//! The state of each item in a history (specification 8.3), computed from a
//! compact outline of the documents.
//!
//! [`crate::history`] and [`crate::search`] both get the state and the
//! superseders of each item from [`solve`], so they always agree. The outline
//! keeps only what the state depends on: per document its ID, version and
//! parents, and per item its ID, status, whether it is a term, whether it is
//! settled, and its `supersedes` and `derived_from` refs. IDs are interned,
//! and items and refs live in flat tables, so an outline of tens of thousands
//! of documents stays small.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use serde::Deserialize;
use serde_json::Value;

use crate::history::ItemState;

/// An interned string.
pub(crate) type Sym = u32;

/// Interned artifact and item IDs.
#[derive(Default)]
pub(crate) struct Interner {
    map: HashMap<String, Sym>,
    names: Vec<String>,
}

impl Interner {
    pub(crate) fn add(&mut self, s: &str) -> Sym {
        if let Some(&sym) = self.map.get(s) {
            return sym;
        }
        let sym = self.names.len() as Sym;
        self.names.push(s.to_string());
        self.map.insert(s.to_string(), sym);
        sym
    }

    pub(crate) fn get(&self, s: &str) -> Option<Sym> {
        self.map.get(s).copied()
    }

    pub(crate) fn name(&self, sym: Sym) -> &str {
        &self.names[sym as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Accepted,
    Rejected,
    Other,
}

impl Status {
    fn of(s: &str) -> Self {
        match s {
            "accepted" => Status::Accepted,
            "rejected" => Status::Rejected,
            _ => Status::Other,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rel {
    Supersedes,
    DerivedFrom,
}

/// A document read for the outline: the same facts from a `Value` or from a
/// JSON line.
pub(crate) struct Parsed<'a> {
    pub(crate) id: Cow<'a, str>,
    pub(crate) version: u64,
    /// `replaces` parents with an artifact and a version.
    replaces: Vec<(Cow<'a, str>, u64)>,
    /// The artifacts of `input` parents and of `replaces` parents to another
    /// artifact, with a version: what orders the chains.
    order: Vec<Cow<'a, str>>,
    /// The items with a string ID, the first one for each ID.
    items: Vec<ParsedItem<'a>>,
}

struct ParsedItem<'a> {
    id: Cow<'a, str>,
    status: Status,
    term: bool,
    settled: bool,
    refs: Vec<ParsedRef<'a>>,
}

struct ParsedRef<'a> {
    rel: Rel,
    artifact: Option<Cow<'a, str>>,
    item: Option<Cow<'a, str>>,
}

/// True if an item was already settled in its last version (an accepted
/// answered question, a critique with a non-open resolution, or a refuted
/// assumption), so removing it in a compacted next version is not a drop.
fn settled(
    item_type: &str,
    status: &str,
    answer: Option<&str>,
    outcome: Option<&str>,
    confirmation: &str,
) -> bool {
    match item_type {
        "open_question" => answer.is_some_and(|a| !a.trim().is_empty()) && status == "accepted",
        "critique" => outcome.is_some_and(|o| !matches!(o, "" | "open")),
        "assumption" => confirmation == "refuted",
        _ => false,
    }
}

fn rel_of(rel: &str) -> Option<Rel> {
    match rel {
        "supersedes" => Some(Rel::Supersedes),
        "derived_from" => Some(Rel::DerivedFrom),
        _ => None,
    }
}

impl<'a> Parsed<'a> {
    /// A document known only by its artifact ID and version.
    pub(crate) fn header(id: &'a str, version: u64) -> Self {
        Parsed {
            id: Cow::Borrowed(id),
            version,
            replaces: Vec::new(),
            order: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Reads a document value. `None` if it has no artifact ID or no version.
    pub(crate) fn from_value(doc: &'a Value) -> Option<Self> {
        let str_of = |v: &'a Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("");
        let id = doc
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())?;
        let version = doc.get("version").and_then(crate::whole_number)?;
        let mut replaces = Vec::new();
        let mut order = Vec::new();
        for p in doc
            .get("parents")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let rel = str_of(p, "rel");
            let (Some(artifact), Some(v)) = (
                p.get("artifact").and_then(Value::as_str),
                p.get("version").and_then(crate::whole_number),
            ) else {
                continue;
            };
            if rel == "replaces" {
                replaces.push((Cow::Borrowed(artifact), v));
            }
            if rel == "input" || (rel == "replaces" && artifact != id) {
                order.push(Cow::Borrowed(artifact));
            }
        }
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        for item in doc
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(map) = item.as_object() else {
                continue;
            };
            let Some(item_id) = map
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            if !seen.insert(item_id) {
                continue;
            }
            let item_type = str_of(item, "type");
            let status = str_of(item, "status");
            let outcome = item.get("resolution").map(|r| str_of(r, "outcome"));
            let refs = item
                .get("refs")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some(ParsedRef {
                        rel: rel_of(str_of(r, "rel"))?,
                        artifact: r.get("artifact").and_then(Value::as_str).map(Cow::Borrowed),
                        item: r.get("item").and_then(Value::as_str).map(Cow::Borrowed),
                    })
                })
                .collect();
            items.push(ParsedItem {
                id: Cow::Borrowed(item_id),
                status: Status::of(status),
                term: item_type == "term",
                settled: settled(
                    item_type,
                    status,
                    item.get("answer").and_then(Value::as_str),
                    outcome,
                    str_of(item, "confirmation"),
                ),
                refs,
            });
        }
        Some(Parsed {
            id: Cow::Borrowed(id),
            version,
            replaces,
            order,
            items,
        })
    }

    /// Reads one JSON line. It reads only the fields the state needs and
    /// skips the others without keeping them. A line that does not have the
    /// usual shape is read as a `Value` instead, so the result is the same as
    /// [`Parsed::from_value`]. `Err` if the line is not JSON; `Ok(None)` if
    /// the document has no artifact ID or no version.
    pub(crate) fn from_line(
        line: &'a str,
        value: &'a mut Option<Value>,
    ) -> Result<Option<Self>, String> {
        match serde_json::from_str::<MapOnly<LineDoc<'a>>>(line) {
            Ok(MapOnly(doc)) => Ok(doc.into_parsed()),
            Err(_) => {
                *value = Some(serde_json::from_str(line).map_err(|e| e.to_string())?);
                Ok(value.as_ref().and_then(Parsed::from_value))
            }
        }
    }

    /// The artifacts that this document points into (other than itself) with
    /// a ref or a parent that can change the state of their items.
    pub(crate) fn points_into(&self) -> impl Iterator<Item = &str> {
        let own = self.id.as_ref();
        self.replaces
            .iter()
            .map(|(a, _)| a.as_ref())
            .chain(
                self.items
                    .iter()
                    .flat_map(|i| i.refs.iter())
                    .filter_map(|r| r.artifact.as_deref()),
            )
            .filter(move |a| *a != own)
    }
}

/// A struct read only from a JSON object. Derived structs also accept an
/// array of their fields, which [`Parsed::from_value`] does not, so such a
/// line falls back to the `Value` path.
struct MapOnly<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for MapOnly<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Object<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Object<T> {
            type Value = T;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
                T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }
        d.deserialize_map(Object(std::marker::PhantomData))
            .map(MapOnly)
    }
}

/// Reads an optional string without copying it when it has no escapes:
/// `#[serde(borrow)]` alone does not borrow through an `Option`.
fn opt_str<'de: 'a, 'a, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Cow<'a, str>>, D::Error> {
    #[derive(Deserialize)]
    struct Str<'a>(#[serde(borrow)] Cow<'a, str>);
    Ok(Option::<Str<'a>>::deserialize(d)?.map(|s| s.0))
}

/// The fields of a JSON line that the state needs. Every other field is
/// skipped.
#[derive(Deserialize)]
struct LineDoc<'a> {
    #[serde(borrow, default, deserialize_with = "opt_str")]
    id: Option<Cow<'a, str>>,
    #[serde(default)]
    version: Option<Value>,
    #[serde(borrow, default)]
    parents: Option<Vec<MapOnly<LineParent<'a>>>>,
    #[serde(borrow, default)]
    items: Option<Vec<MapOnly<LineItem<'a>>>>,
}

#[derive(Deserialize)]
struct LineParent<'a> {
    #[serde(borrow, default, deserialize_with = "opt_str")]
    rel: Option<Cow<'a, str>>,
    #[serde(borrow, default, deserialize_with = "opt_str")]
    artifact: Option<Cow<'a, str>>,
    #[serde(default)]
    version: Option<Value>,
}

#[derive(Deserialize)]
struct LineItem<'a> {
    #[serde(borrow, default, deserialize_with = "opt_str")]
    id: Option<Cow<'a, str>>,
    #[serde(borrow, default, rename = "type", deserialize_with = "opt_str")]
    item_type: Option<Cow<'a, str>>,
    #[serde(borrow, default, deserialize_with = "opt_str")]
    status: Option<Cow<'a, str>>,
    #[serde(borrow, default, deserialize_with = "opt_str")]
    answer: Option<Cow<'a, str>>,
    #[serde(borrow, default)]
    resolution: Option<MapOnly<LineResolution<'a>>>,
    #[serde(borrow, default, deserialize_with = "opt_str")]
    confirmation: Option<Cow<'a, str>>,
    #[serde(borrow, default)]
    refs: Option<Vec<MapOnly<LineRef<'a>>>>,
}

#[derive(Deserialize)]
struct LineResolution<'a> {
    #[serde(borrow, default, deserialize_with = "opt_str")]
    outcome: Option<Cow<'a, str>>,
}

#[derive(Deserialize)]
struct LineRef<'a> {
    #[serde(borrow, default, deserialize_with = "opt_str")]
    rel: Option<Cow<'a, str>>,
    #[serde(borrow, default, deserialize_with = "opt_str")]
    artifact: Option<Cow<'a, str>>,
    #[serde(borrow, default, deserialize_with = "opt_str")]
    item: Option<Cow<'a, str>>,
}

impl<'a> LineDoc<'a> {
    fn into_parsed(self) -> Option<Parsed<'a>> {
        let id = self.id.filter(|s| !s.is_empty())?;
        let version = self.version.as_ref().and_then(crate::whole_number)?;
        let mut replaces = Vec::new();
        let mut order = Vec::new();
        for MapOnly(p) in self.parents.into_iter().flatten() {
            let rel = p.rel.as_deref().unwrap_or("");
            let (Some(artifact), Some(v)) =
                (p.artifact, p.version.as_ref().and_then(crate::whole_number))
            else {
                continue;
            };
            if rel == "input" || (rel == "replaces" && artifact != id) {
                order.push(artifact.clone());
            }
            if rel == "replaces" {
                replaces.push((artifact, v));
            }
        }
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        for MapOnly(item) in self.items.into_iter().flatten() {
            let Some(item_id) = item.id.filter(|s| !s.is_empty()) else {
                continue;
            };
            if !seen.insert(item_id.clone()) {
                continue;
            }
            let item_type = item.item_type.as_deref().unwrap_or("");
            let status = item.status.as_deref().unwrap_or("");
            let refs = item
                .refs
                .into_iter()
                .flatten()
                .filter_map(|MapOnly(r)| {
                    Some(ParsedRef {
                        rel: rel_of(r.rel.as_deref().unwrap_or(""))?,
                        artifact: r.artifact,
                        item: r.item,
                    })
                })
                .collect();
            items.push(ParsedItem {
                status: Status::of(status),
                term: item_type == "term",
                settled: settled(
                    item_type,
                    status,
                    item.answer.as_deref(),
                    item.resolution
                        .map(|MapOnly(r)| r.outcome.unwrap_or_default())
                        .as_deref(),
                    item.confirmation.as_deref().unwrap_or(""),
                ),
                refs,
                id: item_id,
            });
        }
        Some(Parsed {
            id,
            version,
            replaces,
            order,
            items,
        })
    }
}

/// Where a document comes from. When two different documents have the same
/// artifact and version, a current one wins over an archived one, and else
/// the first one given wins, as in [`crate::history`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rank {
    Current,
    Archive,
}

struct Head {
    rank: Rank,
    /// The position of the document among those of its rank, so that a
    /// second reading of the same input finds the same document.
    seq: u64,
    order: Vec<Sym>,
}

struct Body {
    items: (u32, u32),
    replaces: Vec<(Sym, u64)>,
}

struct Item {
    id: Sym,
    status: Status,
    term: bool,
    settled: bool,
    refs: (u32, u32),
}

struct Ref {
    rel: Rel,
    artifact: Option<Sym>,
    item: Option<Sym>,
}

/// The outline of a set of documents. Every document has a head (its rank and
/// the artifacts that order its chain). A document can also have a body (its
/// items), which [`solve`] needs for every version of each artifact whose
/// states it computes.
#[derive(Default)]
pub(crate) struct Outline {
    pub(crate) syms: Interner,
    heads: BTreeMap<(Sym, u64), Head>,
    bodies: BTreeMap<Sym, BTreeMap<u64, Body>>,
    items: Vec<Item>,
    refs: Vec<Ref>,
}

impl Outline {
    /// Adds a document. Its head counts if it wins (see [`Rank`]); its body
    /// is kept only if `keep_body` and it is the document that wins. `seq`
    /// is the position of the document among those of its rank. Returns the
    /// interned artifact ID.
    pub(crate) fn add(&mut self, doc: &Parsed<'_>, rank: Rank, seq: u64, keep_body: bool) -> Sym {
        let art = self.syms.add(&doc.id);
        let key = (art, doc.version);
        let wins = match self.heads.get(&key) {
            None => true,
            Some(h) => rank < h.rank,
        };
        if wins {
            let order = doc.order.iter().map(|a| self.syms.add(a)).collect();
            self.heads.insert(key, Head { rank, seq, order });
            if let Some(versions) = self.bodies.get_mut(&art) {
                versions.remove(&doc.version);
            }
        }
        let has_body = self
            .bodies
            .get(&art)
            .is_some_and(|v| v.contains_key(&doc.version));
        let is_winner = self
            .heads
            .get(&key)
            .is_some_and(|h| h.rank == rank && h.seq == seq);
        if keep_body && !has_body && is_winner {
            let start = self.items.len() as u32;
            for it in &doc.items {
                let rstart = self.refs.len() as u32;
                for r in &it.refs {
                    let artifact = r.artifact.as_deref().map(|a| self.syms.add(a));
                    let item = r.item.as_deref().map(|i| self.syms.add(i));
                    self.refs.push(Ref {
                        rel: r.rel,
                        artifact,
                        item,
                    });
                }
                let id = self.syms.add(&it.id);
                self.items.push(Item {
                    id,
                    status: it.status,
                    term: it.term,
                    settled: it.settled,
                    refs: (rstart, self.refs.len() as u32),
                });
            }
            let replaces = doc
                .replaces
                .iter()
                .map(|(a, v)| (self.syms.add(a), *v))
                .collect();
            self.bodies.entry(art).or_default().insert(
                doc.version,
                Body {
                    items: (start, self.items.len() as u32),
                    replaces,
                },
            );
        }
        art
    }

    /// True if this document won its artifact and version but its body is
    /// not kept yet.
    pub(crate) fn wants_body(&self, art: Sym, version: u64, rank: Rank, seq: u64) -> bool {
        self.heads
            .get(&(art, version))
            .is_some_and(|h| h.rank == rank && h.seq == seq)
            && !self
                .bodies
                .get(&art)
                .is_some_and(|v| v.contains_key(&version))
    }

    /// True if a version of the artifact has no body yet.
    pub(crate) fn missing_body(&self, art: Sym) -> bool {
        let bodies = self.bodies.get(&art);
        self.heads
            .range((art, 0)..=(art, u64::MAX))
            .any(|((_, v), _)| !bodies.is_some_and(|b| b.contains_key(v)))
    }

    /// The order of the chains: inputs and replaced artifacts first
    /// ([`crate::history::chain_order`]), over every artifact with a head.
    pub(crate) fn chain_order(&self) -> Vec<Sym> {
        let arts: BTreeSet<Sym> = self.heads.keys().map(|(a, _)| *a).collect();
        let mut inputs: BTreeMap<&str, BTreeSet<&str>> = arts
            .iter()
            .map(|a| (self.syms.name(*a), BTreeSet::new()))
            .collect();
        for ((art, _), head) in &self.heads {
            for o in &head.order {
                if arts.contains(o) && o != art {
                    inputs
                        .get_mut(self.syms.name(*art))
                        .expect("an artifact")
                        .insert(self.syms.name(*o));
                }
            }
        }
        crate::history::chain_order(&inputs)
            .into_iter()
            .map(|a| self.syms.get(a).expect("an interned artifact"))
            .collect()
    }
}

/// The state and superseders of one item.
pub(crate) struct Solved {
    pub(crate) artifact: Sym,
    pub(crate) id: Sym,
    pub(crate) state: ItemState,
    /// Reference strings, in the order that [`crate::history`] gives.
    pub(crate) superseded_by: Vec<String>,
}

/// Computes the state of every item of the artifacts in `order` that have
/// bodies, following specification 8.3 in the steps of [`crate::history`]:
/// `supersedes` refs of the latest versions, supersession recorded when a
/// version removes an item, carrying across compactions with backward
/// propagation of supersession, then the state of each item. Items come out
/// in the order of the history: by chain, then version, then document order.
pub(crate) fn solve(o: &Outline, order: &[Sym]) -> Vec<Solved> {
    struct It {
        art: Sym,
        id: Sym,
        last_version: u64,
        /// The item in its last version.
        latest: u32,
    }
    let mut items: Vec<It> = Vec::new();
    let mut index: HashMap<(Sym, Sym), usize> = HashMap::new();
    let mut latest_version: HashMap<Sym, u64> = HashMap::new();
    for &art in order {
        let Some(versions) = o.bodies.get(&art) else {
            continue;
        };
        for (&version, body) in versions {
            for k in body.items.0..body.items.1 {
                let id = o.items[k as usize].id;
                let i = *index.entry((art, id)).or_insert_with(|| {
                    items.push(It {
                        art,
                        id,
                        last_version: version,
                        latest: k,
                    });
                    items.len() - 1
                });
                items[i].last_version = version;
                items[i].latest = k;
            }
        }
        if let Some((&last, _)) = versions.iter().next_back() {
            latest_version.insert(art, last);
        }
    }
    let item = |i: &It| &o.items[i.latest as usize];
    let refs_of = |it: &Item| &o.refs[it.refs.0 as usize..it.refs.1 as usize];

    // Replaced artifacts, and versions that compact their own previous version.
    let mut replaced_by: HashMap<Sym, BTreeSet<Sym>> = HashMap::new();
    let mut compacted: BTreeSet<(Sym, u64)> = BTreeSet::new();
    for &art in order {
        for (&version, body) in o.bodies.get(&art).into_iter().flatten() {
            for &(rep_art, rep_ver) in &body.replaces {
                if rep_art == art && rep_ver < version {
                    compacted.insert((art, version));
                } else if rep_art != art && latest_version.contains_key(&rep_art) {
                    replaced_by.entry(rep_art).or_default().insert(art);
                }
            }
        }
    }

    // `supersedes` refs of items in the latest version that are not
    // rejected, and `derived_from` refs to other artifacts.
    let mut superseded_by: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    let mut derived_edges: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    for (i, entry) in items.iter().enumerate() {
        let it = item(entry);
        let art = entry.art;
        let in_latest = entry.last_version == latest_version[&art];
        let rejected = it.status == Status::Rejected;
        for r in refs_of(it) {
            let target_art = r.artifact.unwrap_or(art);
            let target = r.item.and_then(|t| index.get(&(target_art, t)).copied());
            if r.rel == Rel::Supersedes && in_latest && !rejected {
                if let Some(t) = target {
                    if !superseded_by[t].contains(&i) {
                        superseded_by[t].push(i);
                    }
                }
            } else if r.rel == Rel::DerivedFrom && r.artifact.is_some_and(|a| a != art) {
                if let Some(t) = target {
                    if !derived_edges[t].contains(&i) {
                        derived_edges[t].push(i);
                    }
                }
            }
        }
    }

    // Supersession recorded when the next version removes an item, and
    // removals by a compacted next version.
    let mut removed_by_compaction = vec![false; items.len()];
    for i in 0..items.len() {
        let art = items[i].art;
        if items[i].last_version >= latest_version[&art] {
            continue;
        }
        let versions = &o.bodies[&art];
        let Some((&next, body)) = versions.range(items[i].last_version + 1..).next() else {
            continue;
        };
        let mut by: Vec<Sym> = Vec::new();
        for k in body.items.0..body.items.1 {
            let new = &o.items[k as usize];
            if new.status == Status::Rejected {
                continue;
            }
            for r in refs_of(new) {
                if r.rel == Rel::Supersedes
                    && r.artifact.is_none_or(|a| a == art)
                    && r.item == Some(items[i].id)
                    && !by.contains(&new.id)
                {
                    by.push(new.id);
                }
            }
        }
        if by.is_empty() {
            removed_by_compaction[i] = compacted.contains(&(art, next));
        }
        for id in by {
            let j = index[&(art, id)];
            if !superseded_by[i].contains(&j) {
                superseded_by[i].push(j);
            }
        }
    }

    // Items carried across a compaction, and backward propagation of
    // supersession along carried items.
    let carrying = |src: usize, dst: usize| {
        let (s, d) = (&items[src], &items[dst]);
        if replaced_by.get(&s.art).is_some_and(|r| r.contains(&d.art)) {
            return true;
        }
        let source_compacted = removed_by_compaction[src] || replaced_by.contains_key(&s.art);
        source_compacted && item(s).term && item(d).term
    };
    let carried_edges: Vec<Vec<usize>> = (0..items.len())
        .map(|i| {
            derived_edges[i]
                .iter()
                .copied()
                .filter(|&j| carrying(i, j))
                .collect()
        })
        .collect();
    let mut carried_from: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    for (src, targets) in carried_edges.iter().enumerate() {
        for &dst in targets {
            carried_from[dst].push(src);
        }
    }
    let mut queue: VecDeque<usize> = (0..items.len())
        .filter(|&i| !superseded_by[i].is_empty())
        .collect();
    while let Some(dst) = queue.pop_front() {
        let sups = superseded_by[dst].clone();
        for &src in &carried_from[dst] {
            let mut added = false;
            for &by in &sups {
                if !superseded_by[src].contains(&by) {
                    superseded_by[src].push(by);
                    added = true;
                }
            }
            if added {
                queue.push_back(src);
            }
        }
    }

    let reference = |i: &It| {
        crate::reference_string(o.syms.name(i.art), Some(i.last_version), o.syms.name(i.id))
    };
    (0..items.len())
        .map(|i| {
            let it = item(&items[i]);
            let state = if !superseded_by[i].is_empty() {
                ItemState::Superseded
            } else if !carried_edges[i].is_empty() {
                ItemState::Carried
            } else if items[i].last_version < latest_version[&items[i].art] {
                let compacted = removed_by_compaction[i];
                if compacted && it.status == Status::Rejected {
                    ItemState::Rejected
                } else if compacted && it.settled {
                    if it.status == Status::Accepted {
                        ItemState::InForce
                    } else {
                        ItemState::Proposed
                    }
                } else {
                    ItemState::Dropped
                }
            } else {
                match it.status {
                    Status::Rejected => ItemState::Rejected,
                    Status::Accepted => ItemState::InForce,
                    Status::Other => ItemState::Proposed,
                }
            };
            Solved {
                artifact: items[i].art,
                id: items[i].id,
                state,
                superseded_by: superseded_by[i]
                    .iter()
                    .map(|&j| reference(&items[j]))
                    .collect(),
            }
        })
        .collect()
}
