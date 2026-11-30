use ruzstd::encoding::{compress_to_vec, CompressionLevel};
use serde_json::json;
use skopos_core::search::{
    encode_archive, search_all, search_archive, search_lines, Search, Source,
};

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
                    let mut s = Search::new(&query);
                    s.add_docs(&cur).unwrap();
                    s.add_lines(lines.as_bytes()).unwrap();
                    let r = s.finish();
                    let hit = r
                        .hits
                        .iter()
                        .find(|x| x.artifact == item.artifact && x.item == item.id)
                        .unwrap_or_else(|| panic!("{name} {stage} {how}: no hit for {}", item.key));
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
    assert!(checked > 100, "{checked} hits checked");
}
