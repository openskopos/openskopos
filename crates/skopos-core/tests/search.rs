use ruzstd::encoding::{compress_to_vec, CompressionLevel};
use serde_json::json;
use skopos_core::search::{
    encode_archive, search_all, search_archive, search_lines, Search, SearchResult, Source,
    TwoPassSearch,
};

/// The same search with [`Search`] and with [`TwoPassSearch`].
fn both(query: &str, current: &[serde_json::Value], lines: &str) -> [SearchResult; 2] {
    let mut one = Search::new(query);
    one.add_docs(current).unwrap();
    one.add_lines(lines.as_bytes()).unwrap();
    let mut two = TwoPassSearch::new(query);
    two.add_lines(lines.as_bytes()).unwrap();
    two.add_docs(current).unwrap();
    let mut pass = two.finish_scan();
    if pass.needs_archives() {
        pass.add_lines(lines.as_bytes()).unwrap();
    }
    [one.finish(), pass.finish()]
}

fn doc(id: &str, version: u64, items: &str) -> String {
    format!(r#"{{"id":"{id}","version":{version},"kind":"spec","items":[{items}]}}"#)
}

#[test]
fn finds_each_item_once_from_its_newest_version() {
    let lines = [
        doc(
            "pa_0000000000000001",
            1,
            r#"{"id":"D1","type":"decision","status":"proposed","text":"Count seats nightly."}"#,
        ),
        doc(
            "pa_0000000000000001",
            3,
            r#"{"id":"D1","type":"decision","status":"accepted","text":"Count SEATS at the plan change."}"#,
        ),
        doc(
            "pa_0000000000000001",
            2,
            r#"{"id":"D1","type":"decision","status":"proposed","text":"Count seats twice."},{"id":"R1","type":"risk","text":"Late.","mitigation":"Recount seats."}"#,
        ),
        doc(
            "pa_0000000000000002",
            1,
            r#"{"id":"G1","type":"goal","text":"Invoices are right."}"#,
        ),
    ]
    .join("\n");
    let archive = compress_to_vec(lines.as_bytes(), CompressionLevel::Fastest);
    let r = search_archive(archive.as_slice(), "Seats").unwrap();
    assert_eq!(r.documents, 4);
    assert_eq!(r.documents_parsed, 3);
    let hits: Vec<_> = r
        .hits
        .iter()
        .map(|h| {
            (
                h.reference.as_str(),
                h.status.as_str(),
                h.source,
                h.matched_in_latest,
                h.removed_in_version,
                h.versions_matched,
            )
        })
        .collect();
    assert_eq!(
        hits,
        [
            (
                "pa_0000000000000001@3#D1",
                "accepted",
                Source::Archive,
                true,
                None,
                3
            ),
            (
                "pa_0000000000000001@2#R1",
                "",
                Source::Archive,
                false,
                Some(3),
                1
            )
        ]
    );
}

#[test]
fn searches_both_current_and_archive_and_highlights_source_and_staleness() {
    let archived = [
        doc(
            "pa_0000000000000001",
            1,
            r#"{"id":"D1","type":"decision","status":"accepted","text":"Run nightly batch."}"#,
        ),
        doc(
            "pa_0000000000000002",
            1,
            r#"{"id":"D1","type":"decision","status":"accepted","text":"Archived nightly rule."}"#,
        ),
    ]
    .join("\n");
    let archive = compress_to_vec(archived.as_bytes(), CompressionLevel::Fastest);

    let current = vec![
        // pa_1 v2 rejects D1 and rewrites text so "nightly" no longer appears.
        json!({
            "id": "pa_0000000000000001",
            "version": 2,
            "kind": "spec",
            "items": [
                {"id": "D1", "type": "decision", "status": "rejected", "text": "Run on demand instead."}
            ]
        }),
        // pa_3 exists only in current docs.
        json!({
            "id": "pa_0000000000000003",
            "version": 1,
            "kind": "spec",
            "items": [
                {"id": "D1", "type": "decision", "status": "accepted", "text": "Current nightly check."}
            ]
        }),
    ];

    let r = search_all(&current, [archive.as_slice()], "nightly").unwrap();
    assert_eq!(r.hits.len(), 3);
    // Current hits sort before archive-only hits.
    assert_eq!(r.hits[0].artifact, "pa_0000000000000001");
    assert_eq!(r.hits[0].source, Source::Current);
    assert_eq!(r.hits[0].version, 2);
    assert_eq!(r.hits[0].status, "rejected");
    assert_eq!(r.hits[0].matched_version, 1);
    assert_eq!(r.hits[0].matched_source, Source::Archive);
    assert!(!r.hits[0].matched_in_latest);

    assert_eq!(r.hits[1].artifact, "pa_0000000000000003");
    assert_eq!(r.hits[1].source, Source::Current);
    assert_eq!(r.hits[1].matched_source, Source::Current);
    assert!(r.hits[1].matched_in_latest);

    assert_eq!(r.hits[2].artifact, "pa_0000000000000002");
    assert_eq!(r.hits[2].source, Source::Archive);
    assert_eq!(r.hits[2].matched_source, Source::Archive);
    assert!(r.hits[2].matched_in_latest);
}

#[test]
fn reads_concatenated_zstd_frames_and_escaped_unicode() {
    let f1 = compress_to_vec(
        doc(
            "pa_0000000000000001",
            1,
            r#"{"id":"D1","type":"decision","status":"accepted","text":"Visit the caf\u00e9."}"#,
        )
        .as_bytes(),
        CompressionLevel::Fastest,
    );
    let f2 = compress_to_vec(
        format!(
            "\n{}",
            doc(
                "pa_0000000000000002",
                1,
                r#"{"id":"D1","type":"decision","status":"accepted","text":"Another café rule."}"#,
            )
        )
        .as_bytes(),
        CompressionLevel::Fastest,
    );
    let mut multi = f1;
    multi.extend_from_slice(&f2);

    let r = search_archive(multi.as_slice(), "café").unwrap();
    assert_eq!(r.documents, 2);
    assert_eq!(r.hits.len(), 2);
}

#[test]
fn rejects_oversized_zstd_window_and_handles_empty_query() {
    // Minimal Zstandard frame header with window descriptor 0x88 (exp = 17 =>
    // 1 << 27 = 128 MiB > 8 MiB MAX_WINDOW_SIZE).
    let oversized_frame: [u8; 8] = [0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x88, 0x00, 0x00];
    let err = search_archive(oversized_frame.as_slice(), "seat").unwrap_err();
    assert!(err.contains("window size"), "unexpected error: {err}");

    let lines = doc(
        "pa_0000000000000001",
        1,
        r#"{"id":"D1","type":"decision","status":"accepted","text":"Hello."}"#,
    );
    let empty = search_lines(lines.as_bytes(), "   ").unwrap();
    assert!(empty.hits.is_empty());
    assert_eq!(empty.documents, 0);
}

#[test]
fn searches_list_and_nested_fields_and_updates_stale_archive_hits() {
    let lines = [
        doc(
            "pa_0000000000000001",
            1,
            r#"{"id":"T1","type":"term","status":"accepted","text":"Seat","definition":"User.","aliases":["License"],"code_names":["seat_count"]}"#,
        ),
        doc(
            "pa_0000000000000001",
            2,
            r#"{"id":"T1","type":"term","status":"rejected","text":"Seat","definition":"User."}"#,
        ),
    ]
    .join("\n");
    let mut s = Search::new("license");
    s.add_lines(lines.as_bytes()).unwrap();
    let r = s.finish();
    assert_eq!(r.hits.len(), 1);
    assert_eq!(r.hits[0].version, 2);
    assert_eq!(r.hits[0].status, "rejected");
    assert_eq!(r.hits[0].matched_version, 1);
    assert!(!r.hits[0].matched_in_latest);
}

#[test]
fn handles_out_of_order_archive_versions_accurately() {
    // v2 (no match, rejected) appears BEFORE v1 (matches "nightly").
    // Search must still report v2 status="rejected" with removed_in_version=None,
    // not falsely mark the item removed in v2.
    let lines = [
        doc(
            "pa_0000000000000001",
            2,
            r#"{"id":"D1","type":"decision","status":"rejected","text":"Run on demand instead."}"#,
        ),
        doc(
            "pa_0000000000000001",
            1,
            r#"{"id":"D1","type":"decision","status":"accepted","text":"Run nightly batch."}"#,
        ),
    ]
    .join("\n");
    let r = search_lines(lines.as_bytes(), "nightly").unwrap();
    assert_eq!(r.hits.len(), 1);
    assert_eq!(r.hits[0].version, 2);
    assert_eq!(r.hits[0].status, "rejected");
    assert_eq!(r.hits[0].text, "Run on demand instead.");
    assert_eq!(r.hits[0].matched_version, 1);
    assert!(!r.hits[0].matched_in_latest);
    assert_eq!(r.hits[0].removed_in_version, None);
}

#[test]
fn encode_archive_and_to_text_round_trip() {
    let v2 = json!({
        "id": "pa_0000000000000001",
        "version": 2,
        "kind": "spec",
        "items": [
            {"id": "D1", "type": "decision", "status": "accepted", "text": "Count seats at plan change."}
        ]
    });
    let v1 = json!({
        "id": "pa_0000000000000001",
        "version": 1,
        "kind": "spec",
        "items": [
            {"id": "D1", "type": "decision", "status": "accepted", "text": "Count seats nightly."},
            {"id": "D2", "type": "decision", "status": "rejected", "text": "Skip nightly audit."}
        ]
    });
    // Pass out of order; encode_archive orders by (id, version).
    let bytes = encode_archive(&[v2.clone(), v1]).unwrap();
    let res = search_all(&[v2], [bytes.as_slice()], "nightly").unwrap();
    let text = res.to_text();
    assert!(
        text.contains("[current] pa_0000000000000001@2#D1 (accepted) [matched in v1]"),
        "{text}"
    );
    assert!(
        text.contains(
            "[archive] pa_0000000000000001@1#D2 (rejected, dropped) [matched in v1, removed in v2]"
        ),
        "{text}"
    );
    let empty = search_archive(bytes.as_slice(), "absent").unwrap();
    assert_eq!(empty.to_text(), "No matches.\n");
}

/// Search and history agree on the state of every item, before and after a
/// compaction, wherever the documents are: in current files, in an archive in
/// any order, or split between the two.
#[test]
fn hits_have_the_state_that_history_gives() {
    use serde_json::Value;
    use skopos_core::history::history;

    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/history");
    let read = |p: std::path::PathBuf| -> Value {
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    };
    let index = read(dir.join("index.json"));
    let finalize = |mut d: Value| {
        d["status"] = json!("final");
        d["finalized_at"] = json!("2026-11-30T00:00:00Z");
        d
    };
    let mut checked = 0;
    for case in index["cases"].as_array().unwrap() {
        let name = case["case"].as_str().unwrap();
        let mut docs = vec![];
        for entry in std::fs::read_dir(dir.join(name)).unwrap() {
            let path = entry.unwrap().path();
            if !path.ends_with("expected.json") {
                docs.push(read(path));
            }
        }
        docs.sort_by_key(|d| (d["id"].to_string(), d["version"].as_u64()));
        // Before compaction, and after it with the drafts finalized.
        let mut n = 0;
        let compacted = skopos_core::compact::compact(&docs, &Default::default(), &mut || {
            n += 1;
            format!("pa_cmp0000000000{n:03}")
        })
        .unwrap();
        let drafts: Vec<Value> = compacted
            .drafts
            .into_iter()
            .map(|d| finalize(d.doc))
            .collect();
        let mut after = docs.clone();
        after.extend(drafts.iter().cloned());
        for (stage, all, current) in [
            ("before", &docs, &docs[..0]),
            ("after", &after, &drafts[..]),
        ] {
            let h = history(all);
            let latest = |d: &Value| {
                all.iter()
                    .filter(|o| o["id"] == d["id"])
                    .all(|o| o["version"].as_u64() <= d["version"].as_u64())
            };
            let archive_order = |docs: Vec<&Value>, reverse: bool| {
                let mut lines: Vec<String> = docs.iter().map(|d| d.to_string()).collect();
                if reverse {
                    lines.reverse();
                }
                lines.join("\n")
            };
            for item in &h.items {
                let query = all
                    .iter()
                    .filter(|d| d["id"] == item.artifact.as_str())
                    .flat_map(|d| d["items"].as_array().unwrap())
                    .find(|i| i["id"] == item.id.as_str())
                    .map(|i| i["text"].as_str().unwrap().to_string())
                    .unwrap();
                let not_current: Vec<&Value> =
                    all.iter().filter(|d| !current.contains(d)).collect();
                let arrangements: [(&str, Vec<Value>, String); 5] = [
                    ("all current", all.to_vec(), String::new()),
                    (
                        "all archived",
                        vec![],
                        archive_order(all.iter().collect(), false),
                    ),
                    (
                        "archive reversed",
                        vec![],
                        archive_order(all.iter().collect(), true),
                    ),
                    (
                        "drafts current",
                        current.to_vec(),
                        archive_order(not_current.clone(), true),
                    ),
                    (
                        "latest current",
                        all.iter().filter(|d| latest(d)).cloned().collect(),
                        archive_order(all.iter().filter(|d| !latest(d)).collect(), false),
                    ),
                ];
                for (how, cur, lines) in arrangements {
                    for r in both(&query, &cur, &lines) {
                        let hit = r
                            .hits
                            .iter()
                            .find(|x| x.artifact == item.artifact && x.item == item.id)
                            .unwrap_or_else(|| {
                                panic!("{name} {stage} {how}: no hit for {}", item.key)
                            });
                        assert_eq!(
                            (hit.state, &hit.superseded_by),
                            (item.state, &item.superseded_by),
                            "{name} {stage} {how}: {}",
                            item.key
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 100, "{checked} hits checked");
}

/// A small seeded random number generator (xorshift), so the test needs no
/// dependency and fails the same way every time.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

/// A random history: artifacts with versions, statuses, `supersedes` and
/// `derived_from` refs inside and across artifacts, `replaces` parents to
/// other artifacts and to the previous version, `input` parents, terms and
/// settled items. Each item's text has a word of its own.
fn random_history(rng: &mut Rng) -> Vec<serde_json::Value> {
    let arts: Vec<String> = (0..2 + rng.below(5))
        .map(|a| format!("pa_r{:015}", (a * 7919 + rng.below(1000)) % 1000 * 10 + a))
        .collect();
    let ids = ["D1", "D2", "FR1", "T1", "Q1", "A1", "CR1"];
    let mut docs = vec![];
    for (a, art) in arts.iter().enumerate() {
        let versions = 1 + rng.below(3);
        for v in 1..=versions {
            let mut items = vec![];
            for id in ids {
                if !rng.chance(65) {
                    continue;
                }
                let mut item = json!({
                    "id": id,
                    "type": match &id[..1] {
                        "D" => "decision", "F" => "requirement", "T" => "term",
                        "Q" => "open_question", "A" => "assumption", _ => "critique",
                    },
                    "status": (["accepted", "accepted", "proposed", "rejected"][rng.below(4) as usize]),
                    // The word of the item is missing from some versions, so
                    // search skips those archive lines at first.
                    "text": if rng.chance(60) { format!("w{a}x{id} tok") } else { format!("v{v} tok") },
                });
                if id == "Q1" && rng.chance(50) {
                    item["answer"] = json!("Yes.");
                }
                if id == "A1" && rng.chance(50) {
                    item["confirmation"] = json!("refuted");
                }
                if id == "CR1" && rng.chance(50) {
                    item["resolution"] =
                        json!({"outcome": (["open", "accepted"][rng.below(2) as usize])});
                }
                let mut refs = vec![];
                for _ in 0..rng.below(3) {
                    let other = &arts[rng.below(arts.len() as u64) as usize];
                    let rel = ["supersedes", "derived_from"][rng.below(2) as usize];
                    // Often the same ID, as when compaction carries an item.
                    let target = if rng.chance(50) {
                        id
                    } else {
                        ids[rng.below(ids.len() as u64) as usize]
                    };
                    let mut r = json!({"rel": rel, "item": target});
                    if other != art || rel == "derived_from" || rng.chance(30) {
                        r["artifact"] = json!(other);
                        r["version"] = json!(1);
                    }
                    refs.push(r);
                }
                if !refs.is_empty() {
                    item["refs"] = json!(refs);
                }
                items.push(item);
            }
            let mut parents = vec![];
            if v > 1 {
                parents.push(json!({"rel": "previous_version", "artifact": art, "version": v - 1}));
                if rng.chance(30) {
                    parents.push(json!({"rel": "replaces", "artifact": art, "version": v - 1}));
                }
            }
            for _ in 0..rng.below(2) {
                let other = &arts[rng.below(arts.len() as u64) as usize];
                if other != art {
                    let rel = ["replaces", "input"][rng.below(2) as usize];
                    parents.push(json!({"rel": rel, "artifact": other, "version": 1}));
                }
            }
            let mut doc =
                json!({"id": art, "version": v, "kind": "spec", "status": "final", "items": items});
            if !parents.is_empty() {
                doc["parents"] = json!(parents);
            }
            docs.push(doc);
        }
    }
    docs
}

/// Writes a document as one archive line, sometimes in an unusual but valid
/// form: escaped keywords, a version like `2.0`, or `id` after `items`.
fn line_of(doc: &serde_json::Value, rng: &mut Rng) -> String {
    let mut line = doc.to_string();
    if rng.chance(20) {
        line = line.replace("\"supersedes\"", "\"\\u0073upersedes\"");
    }
    if rng.chance(20) {
        let v = doc["version"].as_u64().unwrap();
        line = line.replace(
            &format!("\"version\":{v}}}"),
            &format!("\"version\":{v}.0}}"),
        );
    }
    if rng.chance(20) {
        // Keys come sorted, so `id` is first: move it to the end.
        let id = format!("\"id\":{}", doc["id"]);
        let rest = line.replacen(&format!("{id},"), "", 1);
        line = format!("{},{id}}}", &rest[..rest.len() - 1]);
    }
    line
}

/// Search and history agree on random histories, for each item alone, for a
/// word on every item, with the documents split at random between current
/// documents and archive lines in any order, sometimes with a second,
/// different document for the same artifact version.
#[test]
fn search_and_history_agree_on_random_histories() {
    use skopos_core::history::history;
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut checked = 0;
    for round in 0..300 {
        let docs = random_history(&mut rng);
        let mut current = vec![];
        let mut archived = vec![];
        for d in &docs {
            if rng.chance(30) {
                current.push(d.clone());
            } else {
                archived.push(d.clone());
            }
        }
        // A second document for the same version, with another status.
        if rng.chance(30) && !docs.is_empty() {
            let mut dup = docs[rng.below(docs.len() as u64) as usize].clone();
            for it in dup["items"].as_array_mut().unwrap() {
                it["status"] = json!("rejected");
            }
            archived.push(dup);
        }
        for i in (1..archived.len()).rev() {
            archived.swap(i, rng.below(i as u64 + 1) as usize);
        }
        let lines: Vec<String> = archived.iter().map(|d| line_of(d, &mut rng)).collect();
        let lines = lines.join("\n");
        // A current document wins over an archived one, and else the first.
        let mut all = current.clone();
        all.extend(archived.iter().cloned());
        let h = history(&all);
        let mut queries: Vec<String> = h
            .items
            .iter()
            .map(|i| {
                let a = docs
                    .iter()
                    .position(|d| d["id"] == i.artifact.as_str())
                    .unwrap();
                format!("w{a}x{}", i.id)
            })
            .collect();
        queries.push("tok".into());
        for q in &queries {
            for (engine, r) in both(q, &current, &lines).iter().enumerate() {
                for hit in &r.hits {
                    let item = h.item(&format!("{}#{}", hit.artifact, hit.item)).unwrap();
                    assert_eq!(
                        (
                            hit.state,
                            &hit.superseded_by,
                            hit.status.as_str(),
                            hit.reference.as_str(),
                            hit.text.as_str(),
                        ),
                        (
                            item.state,
                            &item.superseded_by,
                            item.status.as_str(),
                            item.reference.as_str(),
                            item.text.as_str(),
                        ),
                        "round {round}, engine {engine}, query {q:?}: {}#{}\nlines:\n{lines}\ncurrent: {current:?}",
                        hit.artifact,
                        hit.item
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 5000, "{checked} hits checked");
}

/// A replacing artifact with no refs into the artifact it replaces still
/// makes a term carried into a glossary `carried` (specification 8.3, step
/// 6), so search must read the replacing artifact too.
#[test]
fn a_replacing_artifact_without_refs_counts_for_the_state() {
    let a = json!({"id": "pa_a", "version": 1, "items": [
        {"id": "T1", "type": "term", "status": "accepted", "text": "Seat", "definition": "A user."}]});
    let r = json!({"id": "pa_r", "version": 1, "parents": [{"rel": "replaces", "artifact": "pa_a", "version": 1}],
        "items": [{"id": "D1", "type": "decision", "status": "accepted", "text": "Other."}]});
    let g = json!({"id": "pa_g", "version": 1, "items": [
        {"id": "T1", "type": "term", "status": "accepted", "text": "Seat holder", "definition": "A user.",
         "refs": [{"rel": "derived_from", "artifact": "pa_a", "version": 1, "item": "T1"}]}]});
    let lines = [&a, &r, &g].map(|d| d.to_string()).join("\n");
    for result in both("seat", &[], &lines) {
        let hit = result.hits.iter().find(|h| h.artifact == "pa_a").unwrap();
        assert_eq!(hit.state, skopos_core::history::ItemState::Carried);
    }
}

/// When two artifacts supersede an item, `superseded_by` lists them in the
/// order of the history's chains, which `input` parents set even through an
/// artifact that the hit does not need.
#[test]
fn superseders_follow_the_chain_order_of_input_parents() {
    use skopos_core::history::history;
    let a = json!({"id": "pa_a", "version": 1, "items": [
        {"id": "D1", "type": "decision", "status": "accepted", "text": "Count seats nightly."}]});
    let sup = |id: &str| {
        json!({"id": "pa_".to_string() + id, "version": 1, "items": [
        {"id": "D1", "type": "decision", "status": "accepted", "text": "Count at once.",
         "refs": [{"rel": "supersedes", "artifact": "pa_a", "version": 1, "item": "D1"}]}]})
    };
    let (mut b, x) = (sup("b"), sup("x"));
    // pa_b comes after pa_u, and pa_u after pa_x, so pa_x is listed first.
    b["parents"] = json!([{"rel": "input", "artifact": "pa_u", "version": 1}]);
    let u = json!({"id": "pa_u", "version": 1, "parents": [{"rel": "input", "artifact": "pa_x", "version": 1}],
        "items": [{"id": "G1", "type": "goal", "status": "accepted", "text": "Other."}]});
    let docs = [a, b, x, u];
    let want = history(&docs)
        .item("pa_a#D1")
        .unwrap()
        .superseded_by
        .clone();
    assert_eq!(want, ["pa_x@1#D1", "pa_b@1#D1"]);
    let lines = docs
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    for result in both("nightly", &[], &lines) {
        assert_eq!(result.hits[0].superseded_by, want);
    }
}

/// Checks every hit of both engines against `history` and returns the
/// references of the hits of the two-pass engine.
fn hits_as_history(
    query: &str,
    current: &[serde_json::Value],
    lines: &str,
    one_pass: bool,
) -> Vec<String> {
    let mut all = current.to_vec();
    all.extend(
        lines
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()),
    );
    let h = skopos_core::history::history(&all);
    let results = both(query, current, lines);
    let engines = if one_pass {
        &results[..]
    } else {
        &results[1..]
    };
    for r in engines {
        for hit in &r.hits {
            let item = h.item(&format!("{}#{}", hit.artifact, hit.item)).unwrap();
            assert_eq!(
                (
                    hit.state,
                    &hit.superseded_by,
                    &hit.status,
                    &hit.reference,
                    &hit.text
                ),
                (
                    item.state,
                    &item.superseded_by,
                    &item.status,
                    &item.reference,
                    &item.text
                ),
            );
        }
    }
    results[1]
        .hits
        .iter()
        .map(|h| h.reference.clone())
        .collect()
}

#[test]
fn hits_follow_history_with_unusual_archives() {
    let d1 = |status: &str, text: &str| {
        format!(r#"{{"id":"D1","type":"decision","status":"{status}","text":"{text}"}}"#)
    };
    // Newer versions before the one that matches: the hit comes from the
    // last version that has the item, even if a newer version left it out.
    let lines = [
        doc("pa_1", 2, &d1("rejected", "Count nightly.")),
        r#"{"id":"pa_1","version":3,"parents":[{"rel":"replaces","artifact":"pa_1","version":2}],"items":[{"id":"D2","type":"decision","status":"accepted","text":"Other."}]}"#.into(),
        doc("pa_1", 1, &d1("accepted", "Count seats.")),
    ]
    .join("\n");
    assert_eq!(hits_as_history("seats", &[], &lines, true), ["pa_1@2#D1"]);

    // The item is only in the archived copy of a version that is also
    // current, and history uses the current one.
    let current =
        [serde_json::from_str(&doc("pa_1", 1, &d1("accepted", "Count nightly."))).unwrap()];
    let lines = doc(
        "pa_1",
        1,
        &d1("accepted", "Count seats.").replace("D1", "D9"),
    );
    assert!(hits_as_history("seats", &current, &lines, true).is_empty());

    // Refs written as arrays are not refs, in either engine.
    let lines = [
        doc("pa_1", 1, &d1("accepted", "Count seats.")),
        doc(
            "pa_2",
            1,
            &d1("accepted", "Count at once.")
                .replace('}', r#","refs":[["supersedes","pa_1","D1"]]}"#),
        ),
    ]
    .join("\n");
    assert_eq!(hits_as_history("seats", &[], &lines, true), ["pa_1@1#D1"]);

    // More skipped lines than search keeps: the second pass reads the rest.
    let filler = "x".repeat(1 << 20);
    let mut lines: Vec<String> = (0..9)
        .map(|i| doc(&format!("pa_f{i}"), 1, &d1("accepted", &filler)))
        .collect();
    lines.push(doc(
        "pa_1",
        2,
        &d1("rejected", &format!("Count nightly. {filler}")),
    ));
    lines.push(doc("pa_1", 1, &d1("accepted", "Count seats.")));
    assert_eq!(
        hits_as_history("seats", &[], &lines.join("\n"), false),
        ["pa_1@2#D1"]
    );
}
