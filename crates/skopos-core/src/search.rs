//! Search current documents and compressed archives.
//!
//! An archive is JSON Lines compressed with Zstandard (`.skopos.jsonl.zst`):
//! one document per line, across one or more Zstandard frames, ordered from
//! oldest to newest version per artifact.
//! [`Search`] accumulates both current documents ([`Search::add_doc`] /
//! [`Search::add_docs`]) and archived documents ([`Search::add_archive`] /
//! [`Search::add_lines`]) as a stream. It keeps the text of the matching items
//! (plus current-document items) only, and an outline of the documents (see
//! below), never a whole archived document.
//!
//! Each matching item appears once in [`SearchResult::hits`], tagged with its
//! [`Source`] (`current` or `archive`), its latest known version and status,
//! and whether the query matched only an earlier version (`matched_version`).
//!
//! Each hit also has its state from [`crate::history`] over every document
//! given, current and archived, so search and history agree: an item that is
//! still `accepted` in its own artifact can be `superseded` by another
//! artifact or `carried` into a compacted one. Both get the state from the
//! same code. For this, the search keeps a compact outline of the documents:
//! IDs, versions, parents, statuses and `supersedes` and `derived_from` refs.
//! It computes states only for the artifacts that can change the state of a
//! hit: the artifacts of the hits and, again and again, the artifacts that
//! point into them with a `supersedes` or `derived_from` ref or a `replaces`
//! parent.
//!
//! [`Search`] reads its input once, so it keeps the outline of every line.
//! [`TwoPassSearch`] reads the archives twice and keeps much less. In the
//! first pass it reads a line in full only when the query is on it or the
//! line can point into another artifact; in the second pass
//! ([`HistoryPass`]) it reads only the lines of the artifacts that the hits
//! need, and only when they are needed.

use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Read};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::history::ItemState as State;
use crate::state::{Parsed, Rank, Sym};

/// Maximum Zstandard window size accepted when streaming an archive (8 MiB).
/// Larger windows (such as `--long=27`) can exhaust WebAssembly memory.
pub const MAX_WINDOW_SIZE: u64 = 8 * 1024 * 1024;

/// Where the latest version of a matching item lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// At least one current document holds the item's newest known version.
    Current,
    /// The item's newest known version was seen only in an archive.
    Archive,
}

/// One item that matched the query, returned once per `(artifact, item)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hit {
    /// Reference string of the item's newest known version (`<artifact>@<version>#<item>`).
    pub reference: String,
    pub artifact: String,
    pub item: String,
    #[serde(rename = "type")]
    pub item_type: String,
    /// Status of the item in its newest known version.
    pub status: String,
    /// State of the item in the history of all documents given
    /// ([`crate::history::ItemState`]), such as `superseded` for an accepted
    /// item that another artifact supersedes.
    pub state: crate::history::ItemState,
    /// Reference strings of the items that supersede this item, as in
    /// [`crate::history::ItemHistory::superseded_by`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub superseded_by: Vec<String>,
    /// Newest known version of the item across current docs and archives.
    pub version: u64,
    /// Where the newest known version lives (`current` or `archive`).
    pub source: Source,
    /// Newest version in which the query actually matched. When this is less
    /// than `version` (or `matched_in_latest` is false), the query matched an
    /// older version of the item before it was rewritten or removed.
    pub matched_version: u64,
    /// Where `matched_version` lives (`current` or `archive`).
    pub matched_source: Source,
    /// True if the query matches the item's newest known version (and the
    /// item was not removed in a newer version of its artifact).
    pub matched_in_latest: bool,
    /// Number of distinct versions in which the query matched.
    pub versions_matched: u64,
    /// Text of the item in its newest known version (or in `matched_version`
    /// if the item was removed in a newer version of its artifact).
    pub text: String,
    /// When the item was removed in a newer version of its artifact, that
    /// version number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_in_version: Option<u64>,
}

/// The result of searching current documents and/or archives.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResult {
    pub documents: u64,
    pub documents_parsed: u64,
    pub items_scanned: u64,
    pub hits: Vec<Hit>,
}

#[derive(Deserialize)]
struct Doc {
    #[serde(default)]
    id: String,
    /// A whole number, such as `2` or `2.0`, as in the history; else 0.
    #[serde(default, deserialize_with = "whole_version")]
    version: u64,
    #[serde(default)]
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Resolution {
    #[serde(default)]
    note: Option<String>,
}

#[derive(Deserialize)]
struct Evidence {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    snippet: Option<String>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    id: String,
    #[serde(default, rename = "type")]
    item_type: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    rationale: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    definition: Option<String>,
    #[serde(default)]
    mitigation: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    answer: Option<String>,
    #[serde(default)]
    suggestion: Option<String>,
    #[serde(default)]
    verification: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    code_names: Vec<String>,
    #[serde(default)]
    alternatives: Vec<String>,
    #[serde(default)]
    consequences: Vec<String>,
    #[serde(default)]
    acceptance_criteria: Vec<String>,
    #[serde(default)]
    resolution: Option<Resolution>,
    #[serde(default)]
    evidence: Vec<Evidence>,
}

fn whole_version<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    Ok(crate::whole_number(&Value::deserialize(d)?).unwrap_or(0))
}

/// String fields on a `Value` item searched in addition to `text`.
const STRING_FIELDS: [&str; 8] = [
    "rationale",
    "detail",
    "definition",
    "mitigation",
    "reason",
    "answer",
    "suggestion",
    "verification",
];

/// String-array fields on a `Value` item searched in addition to `text`.
const LIST_FIELDS: [&str; 5] = [
    "aliases",
    "code_names",
    "alternatives",
    "consequences",
    "acceptance_criteria",
];

/// Case-insensitive substring check. Uses zero-allocation byte scanning when
/// `needle_lower` is ASCII, falling back to Unicode lowercasing otherwise.
fn contains(hay: &str, needle_lower: &str, ascii_needle: bool) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    if ascii_needle {
        let nb = needle_lower.as_bytes();
        let hb = hay.as_bytes();
        if nb.len() > hb.len() {
            return false;
        }
        let first_lo = nb[0];
        let first_hi = first_lo.to_ascii_uppercase();
        let end = hb.len() - nb.len();
        let mut i = 0;
        while i <= end {
            let b = hb[i];
            if (b == first_lo || b == first_hi) && hb[i..i + nb.len()].eq_ignore_ascii_case(nb) {
                return true;
            }
            i += 1;
        }
        false
    } else {
        hay.to_lowercase().contains(needle_lower)
    }
}

fn item_matches(it: &Item, q: &str, ascii: bool) -> bool {
    if contains(&it.text, q, ascii) {
        return true;
    }
    for s in [
        &it.rationale,
        &it.detail,
        &it.definition,
        &it.mitigation,
        &it.reason,
        &it.answer,
        &it.suggestion,
        &it.verification,
    ]
    .into_iter()
    .flatten()
    {
        if contains(s, q, ascii) {
            return true;
        }
    }
    for list in [
        &it.aliases,
        &it.code_names,
        &it.alternatives,
        &it.consequences,
        &it.acceptance_criteria,
    ] {
        if list.iter().any(|s| contains(s, q, ascii)) {
            return true;
        }
    }
    if let Some(note) = it.resolution.as_ref().and_then(|r| r.note.as_deref()) {
        if contains(note, q, ascii) {
            return true;
        }
    }
    for ev in &it.evidence {
        if ev.text.as_deref().is_some_and(|s| contains(s, q, ascii))
            || ev.snippet.as_deref().is_some_and(|s| contains(s, q, ascii))
        {
            return true;
        }
    }
    false
}

fn value_item_matches(it: &serde_json::Map<String, Value>, q: &str, ascii: bool) -> bool {
    if it
        .get("text")
        .and_then(Value::as_str)
        .is_some_and(|s| contains(s, q, ascii))
    {
        return true;
    }
    for f in STRING_FIELDS {
        if matches!(it.get(f), Some(Value::String(s)) if contains(s, q, ascii)) {
            return true;
        }
    }
    for f in LIST_FIELDS {
        if let Some(Value::Array(list)) = it.get(f) {
            if list
                .iter()
                .any(|v| matches!(v, Value::String(s) if contains(s, q, ascii)))
            {
                return true;
            }
        }
    }
    if let Some(Value::Object(res)) = it.get("resolution") {
        if matches!(res.get("note"), Some(Value::String(s)) if contains(s, q, ascii)) {
            return true;
        }
    }
    if let Some(Value::Array(ev)) = it.get("evidence") {
        for e in ev {
            if let Some(obj) = e.as_object() {
                if matches!(obj.get("text"), Some(Value::String(s)) if contains(s, q, ascii))
                    || matches!(obj.get("snippet"), Some(Value::String(s)) if contains(s, q, ascii))
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Newest metadata seen for a single `(artifact, item)` across all versions.
struct ItemState {
    latest_version: u64,
    latest_source: Source,
    item_type: String,
    status: String,
    text: String,
    /// Newest version where the query matched, if any.
    matched_version: Option<u64>,
    matched_source: Option<Source>,
    /// Distinct versions where the query matched.
    matched_versions: Vec<u64>,
}

/// Streaming search over current documents and `.skopos.jsonl.zst` archives.
/// It reads each input once; [`TwoPassSearch`] is faster on large archives
/// that can be read twice.
///
/// Feed current documents with [`Self::add_doc`] or [`Self::add_docs`], and
/// archives with [`Self::add_archive`] or [`Self::add_lines`], in any order.
/// When the same artifact version is both current and archived, the current
/// one counts; else the first one given counts.
/// Call [`Self::finish`] to obtain deduplicated [`SearchResult`] hits that
/// distinguish `current` from `archive` and reflect each item's latest version.
///
/// When an archive has versions of the same artifact out of order (newer
/// non-matching versions before an older matching version), `add_lines` keeps
/// the skipped lines of each artifact that has no hit yet and reads the newer
/// ones when an older version matches. It keeps at most 8 MiB of such lines.
/// Past that limit a hit can show the `status`, `text` and `version` of an
/// older version than the one its `state` comes from. [`TwoPassSearch`] has
/// no such limit: it reads the lines it did not keep in its second pass.
pub struct Search {
    query: String,
    ascii_query: bool,
    prefilter: bool,
    documents: u64,
    documents_parsed: u64,
    items_scanned: u64,
    /// Highest version seen for each artifact (and where it lives), used to
    /// detect items removed in a newer version of their artifact.
    artifact_latest: HashMap<String, (u64, Source)>,
    /// Artifacts that currently have at least one matched item, for O(1)
    /// lookup in the streaming prefilter path.
    matched_artifacts: HashSet<String>,
    items: HashMap<(String, String), ItemState>,
    /// The outline of the documents, for the state of each hit.
    outline: crate::state::Outline,
    /// For each artifact, the artifacts that point into it.
    into: HashMap<Sym, Vec<Sym>>,
    /// Keep the outline of every line (one pass), or only of the lines
    /// that need it now (two passes).
    keep_all: bool,
    current_seq: u64,
    archive_seq: u64,
    /// Archive lines of artifacts without a hit that the query is not on:
    /// (version, line), to read if an older version of the artifact matches.
    skipped: HashMap<String, Vec<(u64, String)>>,
    skipped_bytes: usize,
    /// Two passes: for each artifact, the archive lines (by `archive_seq`)
    /// that did not fit in `skipped`. The second pass reads them if the
    /// artifact has a hit.
    not_kept: HashMap<String, Vec<u64>>,
}

/// The most bytes of skipped archive lines that a search keeps.
const MAX_SKIPPED_BYTES: usize = 8 * 1024 * 1024;

impl Search {
    /// Starts a new search for `query` (case-insensitive substring match).
    pub fn new(query: &str) -> Self {
        let q = query.trim().to_lowercase();
        let ascii_query = q.is_ascii();
        // Raw JSON-line prefilter is safe only when the query is ASCII and
        // contains no characters that JSON escapes (`"`, `\`, control chars).
        // Non-ASCII queries disable the prefilter so `\uXXXX` escapes match.
        let prefilter = !q.is_empty()
            && ascii_query
            && !q.chars().any(|c| c == '"' || c == '\\' || c.is_control());
        Self {
            query: q,
            ascii_query,
            prefilter,
            documents: 0,
            documents_parsed: 0,
            items_scanned: 0,
            artifact_latest: HashMap::new(),
            matched_artifacts: HashSet::new(),
            items: HashMap::new(),
            outline: Default::default(),
            into: HashMap::new(),
            keep_all: true,
            current_seq: 0,
            archive_seq: 0,
            skipped: HashMap::new(),
            skipped_bytes: 0,
            not_kept: HashMap::new(),
        }
    }

    /// Adds a single current (non-archived) document directly from `&Value`
    /// without cloning the document tree.
    pub fn add_doc(&mut self, doc: &Value) -> Result<(), String> {
        if self.query.is_empty() {
            return Ok(());
        }
        let Some(obj) = doc.as_object() else {
            return Err("document is not a JSON object".into());
        };
        self.documents += 1;
        self.documents_parsed += 1;
        if let Some(p) = Parsed::from_value(doc) {
            let seq = self.current_seq;
            self.current_seq += 1;
            self.note(&p, Rank::Current, seq);
        }
        let id = obj.get("id").and_then(Value::as_str).unwrap_or("");
        let version = obj
            .get("version")
            .and_then(crate::whole_number)
            .unwrap_or(0);
        if id.is_empty() || version == 0 {
            return Ok(());
        }
        self.record_artifact_version(id, version, Source::Current);
        let had_hit = self.matched_artifacts.contains(id);
        for item_val in obj
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(m) = item_val.as_object() else {
                continue;
            };
            let item_id = m.get("id").and_then(Value::as_str).unwrap_or("");
            if item_id.is_empty() {
                continue;
            }
            self.items_scanned += 1;
            let matched = value_item_matches(m, &self.query, self.ascii_query);
            let item_type = m.get("type").and_then(Value::as_str).unwrap_or("");
            let status = m.get("status").and_then(Value::as_str).unwrap_or("");
            let text = m.get("text").and_then(Value::as_str).unwrap_or("");
            self.record_item(
                id,
                version,
                Source::Current,
                item_id,
                item_type,
                status,
                text,
                matched,
            );
        }
        if !had_hit && self.matched_artifacts.contains(id) {
            self.read_skipped(id, version)?;
        }
        Ok(())
    }

    /// Adds a slice of current (non-archived) documents.
    pub fn add_docs(&mut self, docs: &[Value]) -> Result<(), String> {
        for doc in docs {
            self.add_doc(doc)?;
        }
        Ok(())
    }

    /// Streams a `.skopos.jsonl.zst` archive (one or more Zstandard frames).
    /// Rejects any frame whose window size exceeds [`MAX_WINDOW_SIZE`].
    pub fn add_archive<R: Read>(&mut self, archive: R) -> Result<(), String> {
        if self.query.is_empty() {
            return Ok(());
        }
        let reader = MultiFrameZstd::new(archive, MAX_WINDOW_SIZE);
        self.add_lines(BufReader::with_capacity(1 << 16, reader))
    }

    /// Streams plain JSON Lines as archived documents.
    pub fn add_lines<R: BufRead>(&mut self, mut lines: R) -> Result<(), String> {
        if self.query.is_empty() {
            return Ok(());
        }
        let mut line = String::new();
        loop {
            line.clear();
            let read = lines.read_line(&mut line).map_err(|e| e.to_string())?;
            if read == 0 {
                break;
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                continue;
            }
            self.documents += 1;
            let line_has_query =
                !self.prefilter || contains(trimmed, &self.query, self.ascii_query);
            // Every line goes into the outline: in full when this search keeps
            // everything, the query is on the line, or the line can point
            // into another artifact, and else only its artifact and version.
            let seq = self.archive_seq;
            self.archive_seq += 1;
            let mut value = None;
            let parsed = if self.keep_all || line_has_query || may_point_elsewhere(trimmed) {
                Parsed::from_line(trimmed, &mut value).ok().flatten()
            } else {
                None
            };
            let id_and_version = match &parsed {
                Some(p) => {
                    self.note(p, Rank::Archive, seq);
                    Some((p.id.to_string(), p.version))
                }
                None => header(trimmed).inspect(|(id, v)| {
                    self.outline
                        .add(&Parsed::header(id, *v), Rank::Archive, seq, false);
                }),
            };
            if !line_has_query {
                if let Some((art, ver)) = id_and_version {
                    self.record_artifact_version(&art, ver, Source::Archive);
                    if !self.matched_artifacts.contains(&art) {
                        // Keep the line in case an older version of the
                        // artifact matches later, within a limit.
                        if self.skipped_bytes + trimmed.len() <= MAX_SKIPPED_BYTES {
                            self.skipped_bytes += trimmed.len();
                            self.skipped
                                .entry(art)
                                .or_default()
                                .push((ver, trimmed.to_string()));
                        } else if !self.keep_all {
                            self.not_kept.entry(art).or_default().push(seq);
                        }
                        continue;
                    }
                } else {
                    continue;
                }
            }
            self.documents_parsed += 1;
            let doc: Doc = serde_json::from_str(trimmed).map_err(|e| e.to_string())?;
            let art_id = doc.id.clone();
            let doc_ver = doc.version;
            let had_hit = self.matched_artifacts.contains(&art_id);
            self.ingest_doc(doc, Source::Archive);
            if !had_hit && self.matched_artifacts.contains(&art_id) {
                self.read_skipped(&art_id, doc_ver)?;
            }
        }
        Ok(())
    }

    /// When `artifact` gets its first hit in `version`, reads the newer
    /// versions of it that were skipped, so that the hit has the status,
    /// text and version of the last version that has the item.
    fn read_skipped(&mut self, artifact: &str, version: u64) -> Result<(), String> {
        for (v, line) in self.skipped.remove(artifact).unwrap_or_default() {
            self.skipped_bytes -= line.len();
            if v > version {
                self.documents_parsed += 1;
                let doc: Doc = serde_json::from_str(&line).map_err(|e| e.to_string())?;
                self.ingest_doc(doc, Source::Archive);
            }
        }
        Ok(())
    }

    fn record_artifact_version(&mut self, artifact: &str, version: u64, source: Source) {
        if artifact.is_empty() || version == 0 {
            return;
        }
        if let Some(entry) = self.artifact_latest.get_mut(artifact) {
            if version > entry.0 || (version == entry.0 && source == Source::Current) {
                *entry = (version, source);
            }
        } else {
            self.artifact_latest
                .insert(artifact.to_string(), (version, source));
        }
    }

    /// Adds a document to the outline, with the artifacts it points into.
    fn note(&mut self, p: &Parsed<'_>, rank: Rank, seq: u64) {
        let art = self.outline.add(p, rank, seq, true);
        for a in p.points_into() {
            let target = self.outline.syms.add(a);
            let from = self.into.entry(target).or_default();
            if !from.contains(&art) {
                from.push(art);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_item(
        &mut self,
        doc_id: &str,
        doc_version: u64,
        source: Source,
        item_id: &str,
        item_type: &str,
        status: &str,
        text: &str,
        matched: bool,
    ) {
        // Track every item of current documents (small set) so later archived
        // versions that match an old word still know the item's current text
        // and status; for archives, only allocate on a match or an
        // already-tracked item.
        let key = (doc_id.to_string(), item_id.to_string());
        if source == Source::Archive && !matched && !self.items.contains_key(&key) {
            return;
        }
        let entry = self.items.entry(key).or_insert_with(|| ItemState {
            latest_version: 0,
            latest_source: source,
            item_type: String::new(),
            status: String::new(),
            text: String::new(),
            matched_version: None,
            matched_source: None,
            matched_versions: Vec::new(),
        });
        // The same document wins as in the history: a current document over
        // an archived one, and else the first one.
        if doc_version > entry.latest_version
            || (doc_version == entry.latest_version
                && source == Source::Current
                && entry.latest_source != Source::Current)
        {
            entry.latest_version = doc_version;
            entry.latest_source = source;
            entry.item_type.clear();
            entry.item_type.push_str(item_type);
            entry.status.clear();
            entry.status.push_str(status);
            entry.text.clear();
            entry.text.push_str(text);
        }
        if matched {
            if !self.matched_artifacts.contains(doc_id) {
                self.matched_artifacts.insert(doc_id.to_string());
            }
            if !entry.matched_versions.contains(&doc_version) {
                entry.matched_versions.push(doc_version);
            }
            let newer_match = entry.matched_version.is_none_or(|mv| {
                doc_version > mv || (doc_version == mv && source == Source::Current)
            });
            if newer_match {
                entry.matched_version = Some(doc_version);
                entry.matched_source = Some(source);
            }
        }
    }

    fn ingest_doc(&mut self, doc: Doc, source: Source) {
        if doc.id.is_empty() || doc.version == 0 {
            return;
        }
        self.record_artifact_version(&doc.id, doc.version, source);
        for it in doc.items {
            if it.id.is_empty() {
                continue;
            }
            self.items_scanned += 1;
            let matched = item_matches(&it, &self.query, self.ascii_query);
            self.record_item(
                &doc.id,
                doc.version,
                source,
                &it.id,
                &it.item_type,
                &it.status,
                &it.text,
                matched,
            );
        }
    }

    /// Consumes the search accumulator and returns sorted hits.
    pub fn finish(self) -> SearchResult {
        self.finish_scan().finish()
    }

    /// The artifacts whose states the hits need: the artifacts of the hits,
    /// and again and again the artifacts that point into them.
    fn finish_scan(self) -> HistoryPass {
        let mut closure = HashSet::new();
        let mut todo = Vec::new();
        for a in &self.matched_artifacts {
            if let Some(s) = self.outline.syms.get(a) {
                if closure.insert(s) {
                    todo.push(s);
                }
            }
        }
        while let Some(a) = todo.pop() {
            for &b in self.into.get(&a).into_iter().flatten() {
                if closure.insert(b) {
                    todo.push(b);
                }
            }
        }
        HistoryPass {
            search: self,
            closure,
            archive_seq: 0,
        }
    }

    fn result(self, closure: &HashSet<Sym>) -> SearchResult {
        let order: Vec<Sym> = self
            .outline
            .chain_order()
            .into_iter()
            .filter(|a| closure.contains(a))
            .collect();
        let mut solved: HashMap<(Sym, Sym), (State, Vec<String>)> =
            crate::state::solve(&self.outline, &order)
                .into_iter()
                .map(|s| ((s.artifact, s.id), (s.state, s.superseded_by)))
                .collect();
        let syms = &self.outline.syms;
        let mut hits: Vec<Hit> = self
            .items
            .into_iter()
            .filter_map(|((artifact, item), st)| {
                let matched_version = st.matched_version?;
                let matched_source = st.matched_source?;
                let (art_latest_v, _) = self
                    .artifact_latest
                    .get(&artifact)
                    .copied()
                    .unwrap_or((st.latest_version, st.latest_source));
                let removed_in_version = (art_latest_v > st.latest_version).then_some(art_latest_v);
                let matched_in_latest =
                    removed_in_version.is_none() && matched_version == st.latest_version;
                // `source` tells where the item itself lives (`st.latest_source`):
                // an item that was removed before the current version is only
                // present in the archive, even if its artifact has a newer
                // current version without it.
                let source = st.latest_source;
                // An item that is only in a document that another document
                // of the same artifact version overrules is not in the
                // history, so it is not a hit.
                let (state, superseded_by) = syms
                    .get(&artifact)
                    .zip(syms.get(&item))
                    .and_then(|key| solved.remove(&key))?;
                Some(Hit {
                    reference: format!("{artifact}@{}#{item}", st.latest_version),
                    artifact,
                    item,
                    item_type: st.item_type,
                    status: st.status,
                    state,
                    superseded_by,
                    version: st.latest_version,
                    source,
                    matched_version,
                    matched_source,
                    matched_in_latest,
                    versions_matched: st.matched_versions.len() as u64,
                    text: st.text,
                    removed_in_version,
                })
            })
            .collect();
        // Current hits first, then archive hits; within each group sort by
        // artifact and item ID.
        hits.sort_by(|a, b| {
            let src_rank = |s: Source| match s {
                Source::Current => 0u8,
                Source::Archive => 1u8,
            };
            (src_rank(a.source), &a.artifact, &a.item).cmp(&(
                src_rank(b.source),
                &b.artifact,
                &b.item,
            ))
        });
        SearchResult {
            documents: self.documents,
            documents_parsed: self.documents_parsed,
            items_scanned: self.items_scanned,
            hits,
        }
    }
}

/// The artifact ID and version of a JSON line.
fn header(line: &str) -> Option<(String, u64)> {
    peek_id_and_version(line).or_else(|| {
        let mut value = None;
        Parsed::from_line(line, &mut value)
            .ok()
            .flatten()
            .map(|p| (p.id.into_owned(), p.version))
    })
}

/// True if a JSON line can point into another artifact or order the
/// chains: a `supersedes`, `derived_from` or `replaces` ref or parent, or an
/// `input` parent. A line with an escape can hide one of these words.
fn may_point_elsewhere(line: &str) -> bool {
    line.contains("\\u")
        || (line.contains("\"rel\"")
            && [
                "\"supersedes\"",
                "\"derived_from\"",
                "\"replaces\"",
                "\"input\"",
            ]
            .iter()
            .any(|w| line.contains(w)))
}

/// Quick scan of a JSON line for the top-level `"id"` and `"version"`, in
/// any key order, without allocating for the rest of the line. `None` when it
/// cannot be sure, such as an escaped ID or a version like `2.0`; [`header`]
/// then reads the line in full.
fn peek_id_and_version(line: &str) -> Option<(String, u64)> {
    let bytes = line.as_bytes();
    let mut id: Option<&str> = None;
    let mut version: Option<u64> = None;
    let mut depth = 0u32;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                i += 1;
            }
            b'"' => {
                let start = i + 1;
                i = skip_json_string(bytes, i)?;
                if depth != 1 {
                    continue;
                }
                let key = &line[start..i - 1];
                let mut j = i;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                // A string followed by `:` at the top level is a key.
                if j >= bytes.len() || bytes[j] != b':' {
                    continue;
                }
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                match key {
                    "id" => {
                        if bytes.get(j) != Some(&b'"') {
                            return None;
                        }
                        let end = skip_json_string(bytes, j)?;
                        let val = &line[j + 1..end - 1];
                        if val.is_empty() || val.contains('\\') || id.is_some() {
                            return None;
                        }
                        id = Some(val);
                        i = end;
                    }
                    "version" => {
                        let vs = j;
                        while j < bytes.len() && bytes[j].is_ascii_digit() {
                            j += 1;
                        }
                        if j == vs
                            || version.is_some()
                            || matches!(bytes.get(j), Some(b'.' | b'e' | b'E'))
                        {
                            return None;
                        }
                        version = Some(line[vs..j].parse().ok()?);
                        i = j;
                    }
                    // A key can repeat, and `\\` can hide `id` or `version`.
                    _ if key.contains('\\') => return None,
                    _ => {}
                }
            }
            _ => i += 1,
        }
    }
    Some((id?.to_string(), version?))
}

/// Given `bytes[quote_pos] == b'"'`, returns the index just past the closing
/// quote, respecting `\` escapes.
fn skip_json_string(bytes: &[u8], quote_pos: usize) -> Option<usize> {
    let mut i = quote_pos + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
    None
}

/// Encodes a slice of OpenSkopos documents as a Zstandard-compressed JSON Lines
/// archive (`.skopos.jsonl.zst`), ordered deterministically by `(id, version)`
/// with one compact JSON object per line.
///
/// The returned bytes are a valid RFC 8878 Zstandard frame readable by
/// [`search_archive`], [`Search::add_archive`], and standard `zstd` tools.
pub fn encode_archive(docs: &[Value]) -> Result<Vec<u8>, String> {
    let mut order: Vec<(&str, u64, usize)> = docs
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let id = d.get("id").and_then(Value::as_str).unwrap_or("");
            let ver = d.get("version").and_then(Value::as_u64).unwrap_or(0);
            (id, ver, i)
        })
        .collect();
    order.sort_by(|a, b| a.0.cmp(b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));

    let mut jsonl = Vec::new();
    for (_, _, idx) in order {
        serde_json::to_writer(&mut jsonl, &docs[idx])
            .map_err(|e| format!("cannot serialize document for archive: {e}"))?;
        jsonl.push(b'\n');
    }
    Ok(ruzstd::encoding::compress_to_vec(
        jsonl.as_slice(),
        ruzstd::encoding::CompressionLevel::Fastest,
    ))
}

impl SearchResult {
    /// Formats search results for people: current hits first, then archive
    /// hits, marking each hit with `[current]` or `[archive]` and noting when
    /// the query matched only an older version or a removed item.
    pub fn to_text(&self) -> String {
        if self.hits.is_empty() {
            return "No matches.\n".to_string();
        }
        let mut out = String::new();
        for h in &self.hits {
            use std::fmt::Write as _;
            let src = match h.source {
                Source::Current => "current",
                Source::Archive => "archive",
            };
            let _ = write!(out, "[{src}] {}", h.reference);
            use crate::history::ItemState as S;
            let state = match h.state {
                // The status already says it.
                S::InForce | S::Proposed | S::Rejected => String::new(),
                S::Superseded if !h.superseded_by.is_empty() => {
                    format!("superseded by {}", h.superseded_by.join(", "))
                }
                s => s.words().to_string(),
            };
            match (h.status.is_empty(), state.is_empty()) {
                (false, false) => {
                    let _ = write!(out, " ({}, {state})", h.status);
                }
                (false, true) => {
                    let _ = write!(out, " ({})", h.status);
                }
                (true, false) => {
                    let _ = write!(out, " ({state})");
                }
                (true, true) => {}
            }
            if let Some(removed_v) = h.removed_in_version {
                let _ = write!(
                    out,
                    " [matched in v{}, removed in v{}]",
                    h.matched_version, removed_v
                );
            } else if !h.matched_in_latest {
                let _ = write!(out, " [matched in v{}]", h.matched_version);
            }
            let _ = writeln!(out, "  {}", h.text);
        }
        out
    }
}

/// Search the items of every document in a `.skopos.jsonl.zst` archive for a
/// word or phrase, ignoring case. Each item appears once, with its newest
/// version and whether the query matched the latest version or only an older
/// one.
///
/// This reads the archive once and keeps an outline of every line for the
/// states of the hits. [`TwoPassSearch`] uses less time and memory on large
/// archives when the archive can be read twice.
pub fn search_archive<R: Read>(archive: R, query: &str) -> Result<SearchResult, String> {
    let mut s = Search::new(query);
    s.add_archive(archive)?;
    Ok(s.finish())
}

/// The same search on plain JSON Lines (archived).
pub fn search_lines<R: BufRead>(lines: R, query: &str) -> Result<SearchResult, String> {
    let mut s = Search::new(query);
    s.add_lines(lines)?;
    Ok(s.finish())
}

/// Search current documents and zero or more `.skopos.jsonl.zst` archives
/// together, highlighting which hits are `current` and which live only in
/// `archive`.
///
/// Like [`search_archive`], this reads each archive once. [`TwoPassSearch`]
/// uses less time and memory on large archives.
pub fn search_all<R: Read>(
    current_docs: &[Value],
    archives: impl IntoIterator<Item = R>,
    query: &str,
) -> Result<SearchResult, String> {
    let mut s = Search::new(query);
    s.add_docs(current_docs)?;
    for archive in archives {
        s.add_archive(archive)?;
    }
    Ok(s.finish())
}

/// A search that reads the archives twice to keep memory and time low on
/// large archives. Use it when the archives can be read again, such as bytes
/// in memory or files.
///
/// Feed the first pass like a [`Search`], then call
/// [`TwoPassSearch::finish_scan`]. If [`HistoryPass::needs_archives`] is
/// true, give the [`HistoryPass`] the same archives again, in the same order,
/// then call [`HistoryPass::finish`]. The result is the same as with
/// [`Search`].
///
/// ```
/// use skopos_core::search::TwoPassSearch;
/// let lines = r#"{"id":"pa_1","version":1,"items":[{"id":"D1","type":"decision","status":"accepted","text":"Count seats."}]}
/// {"id":"pa_2","version":1,"items":[{"id":"D1","type":"decision","status":"accepted","text":"Count at once.","refs":[{"rel":"supersedes","artifact":"pa_1","item":"D1"}]}]}"#;
/// let mut s = TwoPassSearch::new("seats");
/// s.add_lines(lines.as_bytes()).unwrap();
/// let mut pass = s.finish_scan();
/// if pass.needs_archives() {
///     pass.add_lines(lines.as_bytes()).unwrap();
/// }
/// let r = pass.finish();
/// assert_eq!(r.hits[0].superseded_by, ["pa_2@1#D1"]);
/// ```
pub struct TwoPassSearch(Search);

impl TwoPassSearch {
    /// Starts a new search for `query` (case-insensitive substring match).
    pub fn new(query: &str) -> Self {
        let mut s = Search::new(query);
        s.keep_all = false;
        Self(s)
    }

    /// Adds a current document. Current documents are read once.
    pub fn add_doc(&mut self, doc: &Value) -> Result<(), String> {
        self.0.add_doc(doc)
    }

    /// Adds current documents.
    pub fn add_docs(&mut self, docs: &[Value]) -> Result<(), String> {
        self.0.add_docs(docs)
    }

    /// First pass over a `.skopos.jsonl.zst` archive.
    pub fn add_archive<R: Read>(&mut self, archive: R) -> Result<(), String> {
        self.0.add_archive(archive)
    }

    /// First pass over plain JSON Lines (archived).
    pub fn add_lines<R: BufRead>(&mut self, lines: R) -> Result<(), String> {
        self.0.add_lines(lines)
    }

    /// Ends the first pass.
    pub fn finish_scan(self) -> HistoryPass {
        self.0.finish_scan()
    }
}

/// The second pass of a [`TwoPassSearch`]: it reads the archived versions of
/// the artifacts that the states of the hits depend on.
pub struct HistoryPass {
    search: Search,
    closure: HashSet<Sym>,
    archive_seq: u64,
}

impl HistoryPass {
    /// True if the hits need archived versions that the first pass did not
    /// keep. When false, [`Self::finish`] can be called at once.
    pub fn needs_archives(&self) -> bool {
        self.closure
            .iter()
            .any(|&a| self.search.outline.missing_body(a))
            || self
                .search
                .not_kept
                .keys()
                .any(|a| self.search.matched_artifacts.contains(a))
    }

    /// Second pass over a `.skopos.jsonl.zst` archive. Give the archives in
    /// the same order as in the first pass.
    pub fn add_archive<R: Read>(&mut self, archive: R) -> Result<(), String> {
        if !self.needs_archives() {
            return Ok(());
        }
        let reader = MultiFrameZstd::new(archive, MAX_WINDOW_SIZE);
        self.add_lines(BufReader::with_capacity(1 << 16, reader))
    }

    /// Second pass over plain JSON Lines.
    pub fn add_lines<R: BufRead>(&mut self, mut lines: R) -> Result<(), String> {
        let needed = self.needs_archives();
        let mut line = String::new();
        loop {
            line.clear();
            if lines.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                break;
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                continue;
            }
            let seq = self.archive_seq;
            self.archive_seq += 1;
            if !needed {
                continue;
            }
            let Some((id, version)) = header(trimmed) else {
                continue;
            };
            // A line of a hit artifact that the first pass skipped and did
            // not keep: read it for the status and text of the hit.
            let search = &mut self.search;
            if search.matched_artifacts.contains(&id)
                && search
                    .not_kept
                    .get(&id)
                    .is_some_and(|seqs| seqs.binary_search(&seq).is_ok())
            {
                search.documents_parsed += 1;
                let doc: Doc = serde_json::from_str(trimmed).map_err(|e| e.to_string())?;
                search.ingest_doc(doc, Source::Archive);
            }
            let outline = &mut self.search.outline;
            let Some(art) = outline.syms.get(&id) else {
                continue;
            };
            if self.closure.contains(&art) && outline.wants_body(art, version, Rank::Archive, seq) {
                let mut value = None;
                if let Ok(Some(p)) = Parsed::from_line(trimmed, &mut value) {
                    outline.add(&p, Rank::Archive, seq, true);
                }
            }
        }
        Ok(())
    }

    /// Returns the sorted hits, each with its state. When
    /// [`Self::needs_archives`] is true, give the second pass every archive
    /// first: else some states and statuses come from incomplete documents.
    pub fn finish(self) -> SearchResult {
        self.search.result(&self.closure)
    }
}

/// Streaming reader over one or more concatenated Zstandard frames (RFC 8878),
/// enforcing a maximum window size before allocating each frame's decode
/// buffer.
struct MultiFrameZstd<R: Read> {
    inner: PeekReader<R>,
    max_window: u64,
    decoder: Option<ruzstd::decoding::FrameDecoder>,
    done: bool,
}

/// Tiny buffered reader that lets us peek the Zstandard frame header (at most
/// 14 bytes) and check EOF between concatenated frames without losing bytes.
struct PeekReader<R: Read> {
    inner: R,
    buf: Vec<u8>,
    pos: usize,
}

impl<R: Read> PeekReader<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            buf: Vec::new(),
            pos: 0,
        }
    }

    fn available(&self) -> &[u8] {
        &self.buf[self.pos..]
    }

    /// Ensures at least `n` bytes are buffered unless EOF is reached first.
    fn fill_to(&mut self, n: usize) -> io::Result<usize> {
        if self.pos > 0 {
            self.buf.drain(..self.pos);
            self.pos = 0;
        }
        while self.buf.len() < n {
            let mut tmp = [0u8; 64];
            let want = (n - self.buf.len()).min(tmp.len());
            let read = self.inner.read(&mut tmp[..want])?;
            if read == 0 {
                break;
            }
            self.buf.extend_from_slice(&tmp[..read]);
        }
        Ok(self.buf.len())
    }

    fn consume(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.buf.len());
        if self.pos == self.buf.len() {
            self.buf.clear();
            self.pos = 0;
        }
    }
}

impl<R: Read> Read for PeekReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos < self.buf.len() {
            let avail = &self.buf[self.pos..];
            let n = avail.len().min(out.len());
            out[..n].copy_from_slice(&avail[..n]);
            self.consume(n);
            return Ok(n);
        }
        self.inner.read(out)
    }
}

const ZSTD_MAGIC: u32 = 0xFD2F_B528;
const SKIPPABLE_MAGIC_MIN: u32 = 0x184D_2A50;
const SKIPPABLE_MAGIC_MAX: u32 = 0x184D_2A5F;

/// Inspects a Zstandard frame header from `bytes` without consuming them.
/// Returns `Ok(Some(skip_len))` for a skippable frame, `Ok(None)` for a valid
/// data frame whose window fits in `max_window`, or an `io::Error` if invalid
/// or over the window cap.
fn inspect_zstd_header(bytes: &[u8], max_window: u64) -> io::Result<Option<u64>> {
    if bytes.len() < 4 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated Zstandard frame header",
        ));
    }
    let magic = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if (SKIPPABLE_MAGIC_MIN..=SKIPPABLE_MAGIC_MAX).contains(&magic) {
        if bytes.len() < 8 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated Zstandard skippable frame",
            ));
        }
        let len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as u64;
        return Ok(Some(8 + len));
    }
    if magic != ZSTD_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("not a Zstandard frame (magic 0x{magic:08x})"),
        ));
    }
    if bytes.len() < 5 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated Zstandard frame descriptor",
        ));
    }
    let desc = bytes[4];
    let single_segment = (desc & 0x20) != 0;
    let dict_id_flag = desc & 0x03;
    let fcs_flag = desc >> 6;
    let mut offset = 5usize;

    let window_size = if !single_segment {
        if bytes.len() <= offset {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated Zstandard window descriptor",
            ));
        }
        let wd = bytes[offset];
        let exp = (wd >> 3) as u64;
        let mantissa = (wd & 0x07) as u64;
        let base = 1u64.checked_shl((10 + exp) as u32).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "Zstandard window too large")
        })?;
        base + (base / 8) * mantissa
    } else {
        let dict_bytes = match dict_id_flag {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 4,
            _ => unreachable!(),
        };
        offset += dict_bytes;
        let fcs_bytes = match fcs_flag {
            0 => 1,
            1 => 2,
            2 => 4,
            3 => 8,
            _ => unreachable!(),
        };
        if bytes.len() < offset + fcs_bytes {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated Zstandard frame content size",
            ));
        }
        let mut fcs = 0u64;
        for i in 0..fcs_bytes {
            fcs |= (bytes[offset + i] as u64) << (8 * i);
        }
        if fcs_bytes == 2 {
            fcs += 256;
        }
        fcs
    };

    if window_size > max_window {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "archive Zstandard window size {window_size} bytes exceeds the {max_window}-byte limit"
            ),
        ));
    }
    Ok(None)
}

impl<R: Read> MultiFrameZstd<R> {
    fn new(inner: R, max_window: u64) -> Self {
        Self {
            inner: PeekReader::new(inner),
            max_window,
            decoder: None,
            done: false,
        }
    }

    fn start_next_frame(&mut self) -> io::Result<bool> {
        loop {
            let have = self.inner.fill_to(18)?;
            if have == 0 {
                self.done = true;
                return Ok(false);
            }
            match inspect_zstd_header(self.inner.available(), self.max_window)? {
                Some(skip_total) => {
                    // Discard skippable frame bytes.
                    let mut left = skip_total;
                    let mut sink = [0u8; 1024];
                    while left > 0 {
                        let chunk = (left as usize).min(sink.len());
                        let n = self.inner.read(&mut sink[..chunk])?;
                        if n == 0 {
                            return Err(io::Error::new(
                                io::ErrorKind::UnexpectedEof,
                                "truncated Zstandard skippable frame payload",
                            ));
                        }
                        left -= n as u64;
                    }
                    continue;
                }
                None => {
                    let mut dec = self.decoder.take().unwrap_or_default();
                    dec.reset(&mut self.inner)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
                    self.decoder = Some(dec);
                    return Ok(true);
                }
            }
        }
    }
}

impl<R: Read> Read for MultiFrameZstd<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() || self.done {
            return Ok(0);
        }
        loop {
            if self.decoder.is_none() && !self.start_next_frame()? {
                return Ok(0);
            }
            let dec = self.decoder.as_mut().expect("frame started");
            while dec.can_collect() < buf.len() && !dec.is_finished() {
                let need = buf.len() - dec.can_collect();
                dec.decode_blocks(
                    &mut self.inner,
                    ruzstd::decoding::BlockDecodingStrategy::UptoBytes(need),
                )
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
            }
            if dec.can_collect() > 0 {
                return dec.read(buf);
            }
            // Frame finished and drained; advance to the next concatenated frame.
            if !self.start_next_frame()? {
                return Ok(0);
            }
        }
    }
}
