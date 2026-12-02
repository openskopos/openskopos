//! Runs the `skopos` binary: the conformance cases, and each command.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{json, Value};

fn skopos(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_skopos"))
        .args(args)
        .output()
        .expect("skopos runs")
}

fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance")
}

fn cases(dir: &str) -> Vec<Value> {
    let text = fs::read_to_string(conformance().join(dir).join("index.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["cases"]
        .as_array()
        .unwrap()
        .clone()
}

/// A new empty folder for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("skopos-cli-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn stdout_json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)))
}

#[test]
fn check_accepts_every_valid_case() {
    let files: Vec<String> = cases("valid")
        .iter()
        .map(|c| {
            conformance()
                .join("valid")
                .join(c["file"].as_str().unwrap())
                .display()
                .to_string()
        })
        .collect();
    let mut args = vec!["check", "--json"];
    args.extend(files.iter().map(String::as_str));
    let out = skopos(&args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let results = stdout_json(&out);
    assert_eq!(results.as_array().unwrap().len(), files.len());
    for r in results.as_array().unwrap() {
        assert_eq!(r["problems"], json!([]), "{}", r["file"]);
    }
}

#[test]
fn check_rejects_every_invalid_case_for_its_rule() {
    // One run for all cases, so that the schema compiles one time.
    let cases = cases("invalid");
    let paths: Vec<String> = cases
        .iter()
        .map(|c| {
            conformance()
                .join("invalid")
                .join(c["file"].as_str().unwrap())
                .display()
                .to_string()
        })
        .collect();
    let mut args = vec!["check", "--json"];
    args.extend(paths.iter().map(String::as_str));
    let out = skopos(&args);
    assert_eq!(out.status.code(), Some(1));
    let results = stdout_json(&out);
    let results = results.as_array().unwrap();
    assert_eq!(results.len(), cases.len());
    for (case, result) in cases.iter().zip(results) {
        let file = case["file"].as_str().unwrap();
        let rule = case["rule"].as_str().unwrap();
        let problems = result["problems"].as_array().unwrap();
        let rules: BTreeSet<Option<&str>> = problems.iter().map(|p| p["rule"].as_str()).collect();
        match case["check"].as_str().unwrap() {
            "schema" => assert!(
                rules.contains(&None),
                "invalid/{file} must fail the schema: {problems:#?}"
            ),
            _ => assert_eq!(
                rules,
                BTreeSet::from([Some(rule)]),
                "invalid/{file} must break only {rule}"
            ),
        }
    }
}

#[test]
fn check_writes_one_line_for_each_problem() {
    let path = conformance().join("invalid/duplicate-item-id.json");
    let out = skopos(&["check", path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("duplicate-item-id.json: /items/"),
        "{stdout}"
    );
    assert!(stdout.contains("[unique-item-ids]"), "{stdout}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("1 problem in 1 of 1 file."), "{stderr}");
}

#[test]
fn check_reports_a_file_that_it_cannot_read() {
    let dir = temp_dir("unreadable");
    let bad = dir.join("broken.json");
    fs::write(&bad, "{ not json").unwrap();
    let txt = dir.join("intent.txt");
    fs::write(&txt, "# Intent\n").unwrap();
    let out = skopos(&[
        "check",
        "--json",
        bad.to_str().unwrap(),
        txt.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let results = stdout_json(&out);
    assert!(results[0]["problems"][0]["message"]
        .as_str()
        .unwrap()
        .contains("not valid JSON"));
    assert!(results[1]["problems"][0]["message"]
        .as_str()
        .unwrap()
        .contains(".md"));
}

#[test]
fn convert_to_yaml_and_back_keeps_the_document() {
    let dir = temp_dir("convert");
    let source = conformance().join("valid/spec-all-types-v3.json");
    let yaml = dir.join("spec.skopos.yaml");
    let json_out = dir.join("spec.skopos.json");
    assert!(skopos(&[
        "convert",
        "--to",
        "yaml",
        source.to_str().unwrap(),
        "-o",
        yaml.to_str().unwrap()
    ])
    .status
    .success());
    let out = skopos(&["convert", "--to", "json", yaml.to_str().unwrap()]);
    assert!(out.status.success());
    fs::write(&json_out, &out.stdout).unwrap();
    let original: Value = serde_json::from_str(&fs::read_to_string(&source).unwrap()).unwrap();
    assert_eq!(stdout_json(&out), original);
    assert!(
        skopos(&["check", yaml.to_str().unwrap(), json_out.to_str().unwrap()])
            .status
            .success()
    );
}

#[test]
fn check_fix_applies_certain_fixes_and_keeps_the_rest() {
    let dir = temp_dir("check-fix");
    let invalid = conformance().join("invalid");
    for f in ["duplicate-item-id.json", "constraint-without-modality.json"] {
        fs::copy(invalid.join(f), dir.join(f)).unwrap();
    }
    let dup = dir.join("duplicate-item-id.json");
    let modality = dir.join("constraint-without-modality.json");
    let before = fs::read_to_string(&modality).unwrap();

    let out = skopos(&["check", dup.to_str().unwrap(), modality.to_str().unwrap()]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("1 problem can be fixed with skopos check --fix."),
        "{err}"
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("\n  C1 needs a modality: always, never, ask_first, prefer or avoid.\n"),
        "{text}"
    );

    let out = skopos(&[
        "check",
        "--fix",
        dup.to_str().unwrap(),
        modality.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("duplicate-item-id.json: fixed: Give the second S1 the ID S4\n"),
        "{text}"
    );
    let doc: Value = serde_json::from_str(&fs::read_to_string(&dup).unwrap()).unwrap();
    assert_eq!(doc["items"][2]["id"], "S4");
    // A problem that needs a person changes nothing.
    assert_eq!(fs::read_to_string(&modality).unwrap(), before);

    let out = skopos(&["check", dup.to_str().unwrap()]);
    assert!(out.status.success());
}

#[test]
fn fmt_writes_the_canonical_layout() {
    let dir = temp_dir("fmt");
    let file = dir.join("doc.skopos.json");
    fs::write(
        &file,
        r#"{"items":[],"title":"Short","kind":"intent","version":1,"id":"pa_7Hk2mQ9xR4tV8wZ1","status":"draft","created_at":"2026-11-05T09:00:00Z","$schema":"https://openskopos.org/schema/artifact/0.3.json"}"#,
    )
    .unwrap();
    let path = file.to_str().unwrap();
    let out = skopos(&["fmt", "--check", path]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("doc.skopos.json"));

    assert!(skopos(&["fmt", path]).status.success());
    let text = fs::read_to_string(&file).unwrap();
    assert!(
        text.starts_with(
            "{\n  \"$schema\": \"https://openskopos.org/schema/artifact/0.3.json\",\n  \"id\": "
        ),
        "{text}"
    );
    assert!(
        text.ends_with("\"created_at\": \"2026-11-05T09:00:00Z\"\n}\n"),
        "{text}"
    );
    assert!(skopos(&["fmt", "--check", path]).status.success());
}

#[test]
fn ids_gives_new_items_ids_from_the_counters() {
    let dir = temp_dir("ids");
    let file = dir.join("intent.skopos.yaml");
    fs::write(
        &file,
        "$schema: https://openskopos.org/schema/artifact/0.3.json\n\
         id: pa_7Hk2mQ9xR4tV8wZ1\nversion: 1\nkind: intent\ntitle: Downgrades\nstatus: draft\n\
         id_counters:\n  G: 3\n\
         items:\n\
         - id: G2\n  type: goal\n  text: Customers can lower their bill.\n  status: accepted\n\
         - type: goal\n  text: Support spends less time on downgrades.\n  status: proposed\n\
         - type: constraint\n  text: Ask before adding a migration.\n  status: proposed\n  modality: ask_first\n  approver: Tech lead\n\
         created_at: '2026-11-05T09:00:00Z'\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();

    let out = skopos(&["check", path]);
    assert_eq!(out.status.code(), Some(1), "items with no ID are not valid");
    let out = skopos(&["ids", "--check", path]);
    assert_eq!(out.status.code(), Some(1));

    let out = skopos(&["ids", path]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("/items/1 gets G4, /items/2 gets C1, id_counters changes"),
        "{stdout}"
    );
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("- id: G4\n  type: goal\n"), "{text}");
    assert!(text.contains("id_counters:\n  G: 4\n  C: 1\n"), "{text}");
    assert!(skopos(&["check", path]).status.success());
    assert!(skopos(&["ids", "--check", path]).status.success());
}

#[test]
fn ids_assigns_document_and_participant_ids_from_scratch() {
    let dir = temp_dir("ids-from-scratch");
    let file = dir.join("intent.skopos.yaml");
    fs::write(
        &file,
        "$schema: https://openskopos.org/schema/artifact/0.3.json\n\
         version: 1\nkind: intent\ntitle: Downgrades\nstatus: draft\n\
         participants:\n\
         - name: Mateo\n  kind: human\n\
         - name: Priya\n  kind: human\n\
         decider: Mateo\n\
         items:\n\
         - type: goal\n  text: Customers can lower their bill.\n  status: accepted\n\
         - type: constraint\n  text: Ask before adding a migration.\n  status: accepted\n  modality: ask_first\n  approver: Priya\n\
         - type: open_question\n  text: Do guests count?\n  status: proposed\n  owner: Mateo\n\
         created_at: '2026-11-11T09:00:00Z'\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();

    let out = skopos(&["ids", path]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("/id gets pa_"), "{stdout}");
    assert!(
        stdout.contains("/participants/0 gets P1, /participants/1 gets P2"),
        "{stdout}"
    );
    assert!(
        stdout.contains("/items/0 gets G1, /items/1 gets C1, /items/2 gets Q1"),
        "{stdout}"
    );
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("decider: P1\n"), "{text}");
    assert!(text.contains("approver: P2\n"), "{text}");
    assert!(text.contains("owner: P1\n"), "{text}");
    assert!(skopos(&["check", path]).status.success(), "{text}");
    // Running `skopos ids` a second time changes nothing and preserves the IDs.
    let again = skopos(&["ids", path]);
    assert!(again.status.success());
    assert!(again.stdout.is_empty());
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn ids_rejects_an_item_with_no_type() {
    let dir = temp_dir("ids-no-type");
    let file = dir.join("doc.json");
    let before = r#"{"items": [{"text": "No type"}]}"#;
    fs::write(&file, before).unwrap();
    let out = skopos(&["ids", file.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("/items/0/type"));
    assert_eq!(fs::read_to_string(&file).unwrap(), before);
}

/// The files of the Markdown cases in one group of `conformance/markdown/`.
fn markdown_files(group: &str) -> Vec<String> {
    let text = fs::read_to_string(conformance().join("markdown/index.json")).unwrap();
    let index: Value = serde_json::from_str(&text).unwrap();
    index[group]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let dir = conformance()
                .join("markdown")
                .join(group)
                .join(c["case"].as_str().unwrap());
            dir.join(c["file"].as_str().unwrap()).display().to_string()
        })
        .collect()
}

#[test]
fn check_reads_markdown() {
    let files = markdown_files("generous");
    let mut args = vec!["check"];
    args.extend(files.iter().map(String::as_str));
    let out = skopos(&args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // The warnings go to standard error, with their lines.
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("SPEC.md: warning: line 16: "), "{stderr}");

    for file in markdown_files("invalid") {
        let out = skopos(&["check", "--json", &file]);
        assert_eq!(out.status.code(), Some(1), "{file}");
        let problems = &stdout_json(&out)[0]["problems"];
        assert!(!problems.as_array().unwrap().is_empty(), "{file}");
    }
}

#[test]
fn convert_to_markdown_and_back_keeps_the_document() {
    let dir = temp_dir("convert-md");
    let source = conformance().join("valid/spec-all-types-v3.json");
    let md = dir.join("SPEC.md");
    assert!(skopos(&[
        "convert",
        "--to",
        "md",
        source.to_str().unwrap(),
        "-o",
        md.to_str().unwrap()
    ])
    .status
    .success());
    let out = skopos(&["convert", "--to", "json", md.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let original: Value = serde_json::from_str(&fs::read_to_string(&source).unwrap()).unwrap();
    // Markdown keeps the order of items within a type, and every field.
    let by_id = |d: &Value| {
        let mut items = d["items"].as_array().unwrap().clone();
        items.sort_by_key(|i| i["id"].as_str().unwrap().to_string());
        items
    };
    let back = stdout_json(&out);
    assert_eq!(by_id(&back), by_id(&original));
    let mut a = back.clone();
    let mut b = original.clone();
    a.as_object_mut().unwrap().remove("items");
    b.as_object_mut().unwrap().remove("items");
    assert_eq!(a, b);
}

#[test]
fn convert_to_markdown_copies_material_from_inputs() {
    let case = conformance().join("markdown/round-trip/03-copied-material");
    let input = case.join("inputs/pa_3fQ8nV2kLm7Xc1Rt@1.json");
    let out = skopos(&[
        "convert",
        "--to",
        "markdown",
        case.join("document.json").to_str().unwrap(),
        "--input",
        input.to_str().unwrap(),
    ]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("\n## From other artifacts\n"), "{text}");
    assert!(text.contains("\n- pa_3fQ8nV2kLm7Xc1Rt@1#CR1: "), "{text}");
}

#[test]
fn import_stores_the_next_version() {
    let dir = temp_dir("import");
    for (case, version, message) in [
        ("01-edit-final-version", 3, "new draft version 3"),
        ("02-unchanged-final-version", 2, "no change"),
        ("03-edit-draft", 3, "replaces draft version 3"),
    ] {
        let case_dir = conformance().join("markdown/next-version").join(case);
        let output = dir.join(format!("{case}.json"));
        let out = skopos(&[
            "import",
            case_dir.join("edited.md").to_str().unwrap(),
            "--stored",
            case_dir.join("stored.json").to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{case}: {stderr}");
        assert!(stderr.contains(message), "{case}: {stderr}");
        let got: Value = serde_json::from_str(&fs::read_to_string(&output).unwrap()).unwrap();
        assert_eq!(got["version"], version, "{case}");
        assert!(skopos(&["check", output.to_str().unwrap()])
            .status
            .success());
    }
}

#[test]
fn fmt_and_ids_do_not_take_markdown() {
    let file = conformance().join("markdown/generous/01-start-from-scratch/INTENT.md");
    for command in ["fmt", "ids"] {
        let out = skopos(&[command, file.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&out.stderr).contains("skopos convert"));
    }
}

#[test]
fn import_of_an_unchanged_draft_says_that_it_replaces_the_draft() {
    let dir = temp_dir("import-draft");
    let stored = conformance().join("markdown/round-trip/01-all-item-types/document.json");
    let md = dir.join("SPEC.md");
    assert!(skopos(&[
        "convert",
        "--to",
        "md",
        stored.to_str().unwrap(),
        "-o",
        md.to_str().unwrap()
    ])
    .status
    .success());
    let out = skopos(&[
        "import",
        md.to_str().unwrap(),
        "--stored",
        stored.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(stderr.contains("replaces draft version 3"), "{stderr}");
    let original: Value = serde_json::from_str(&fs::read_to_string(&stored).unwrap()).unwrap();
    assert_eq!(stdout_json(&out)["version"], original["version"]);
}

fn valid(file: &str) -> String {
    conformance().join("valid").join(file).display().to_string()
}

fn fixture(file: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../skopos-core/tests/fixtures")
        .join(file)
        .display()
        .to_string()
}

#[test]
fn export_writes_the_files_of_each_tool() {
    let doc = valid("spec-all-types-v3.json");
    // The file with the requirements, and the file with the note.
    for (tool, file, note) in [
        (
            "openspec",
            "openspec/changes/seat-limits-v3/specs/seat-limits/spec.md",
            "openspec/changes/seat-limits-v3/proposal.md",
        ),
        (
            "kiro",
            ".kiro/specs/seat-limits/requirements.md",
            ".kiro/specs/seat-limits/requirements.md",
        ),
        (
            "speckit",
            "specs/001-seat-limits/spec.md",
            "specs/001-seat-limits/spec.md",
        ),
    ] {
        let dir = temp_dir(&format!("export-{tool}"));
        let root = dir.to_str().unwrap();
        let args = [
            "export",
            &doc,
            "--to",
            tool,
            "-o",
            root,
            "--name",
            "seat limits",
        ];
        let out = skopos(&args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = fs::read_to_string(dir.join(file)).unwrap();
        assert!(text.contains("`pa_2Xc5Rv8Tn1Mb4Kz7@3#FR4`"), "{text}");
        let text = fs::read_to_string(dir.join(note)).unwrap();
        assert!(text.contains("## Not exported"), "{text}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("pa_2Xc5Rv8Tn1Mb4Kz7@3#CR1 (critique)"),
            "{stderr}"
        );

        // A second export does not write over the files without --force.
        let again = skopos(&args);
        assert_eq!(again.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&again.stderr).contains("--force"));
        let mut forced = args.to_vec();
        forced.push("--force");
        assert!(skopos(&forced).status.success());
    }
}

#[test]
fn export_dry_run_writes_nothing() {
    let dir = temp_dir("export-dry-run");
    let out = skopos(&[
        "export",
        &valid("intent-lock-intent-v2.json"),
        "--to",
        "kiro",
        "-o",
        dir.to_str().unwrap(),
        "--dry-run",
    ]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("requirements.md"));
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
}

#[test]
fn export_to_speckit_takes_the_next_feature_number() {
    let dir = temp_dir("export-speckit-number");
    fs::create_dir_all(dir.join("specs/001-login")).unwrap();
    fs::create_dir_all(dir.join("specs/004-billing")).unwrap();
    // Spec Kit does not count timestamp folders or prefixes of fewer than
    // three digits.
    fs::create_dir_all(dir.join("specs/20261110-093000-login")).unwrap();
    fs::create_dir_all(dir.join("specs/42-old")).unwrap();
    let root = dir.to_str().unwrap();
    let doc = valid("spec-all-types-v3.json");
    let out = skopos(&[
        "export", &doc, "--to", "speckit", "-o", root, "--name", "seats",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(dir.join("specs/005-seats/spec.md").exists());
    // The same name keeps its number.
    let out = skopos(&[
        "export", &doc, "--to", "speckit", "-o", root, "--name", "seats", "--force",
    ]);
    assert!(out.status.success());
    assert!(!dir.join("specs/006-seats").exists());
}

#[test]
fn export_refuses_an_invalid_document() {
    let dir = temp_dir("export-invalid");
    let file = dir.join("doc.json");
    fs::write(&file, r#"{"items": []}"#).unwrap();
    let out = skopos(&[
        "export",
        file.to_str().unwrap(),
        "--to",
        "kiro",
        "-o",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!dir.join(".kiro").exists());
}

#[test]
fn diff_names_items_by_id() {
    let old = fixture("spec-v2.json");
    let new = valid("spec-all-types-v3.json");
    let out = skopos(&["diff", &old, &new]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.starts_with("pa_2Xc5Rv8Tn1Mb4Kz7@2 -> pa_2Xc5Rv8Tn1Mb4Kz7@3\n"),
        "{text}"
    );
    assert!(text.contains("superseded FR2  by FR4\n"), "{text}");

    let out = skopos(&["diff", "--json", &old, &new]);
    let json = stdout_json(&out);
    assert_eq!(json["superseded"][0]["id"], "FR2");
    assert_eq!(json["added"][0]["id"], "FR4");
    assert_eq!(json["changed"][0]["id"], "S2");
}

#[test]
fn render_shows_text_and_html() {
    let old = fixture("spec-v2.json");
    let new = valid("spec-all-types-v3.json");
    let out = skopos(&["render", &new, "--previous", &old, "--width", "60"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    // Not a terminal: no colors.
    assert!(!text.contains('\x1b'), "{text}");
    assert!(
        text.contains("Since version 2: 6 added, 5 changed, 1 superseded."),
        "{text}"
    );
    assert!(text.lines().all(|l| l.chars().count() <= 60), "{text}");

    let dir = temp_dir("render");
    let css = dir.join("brand.css");
    fs::write(&css, ":root { --sk-accent: #e8512f; }").unwrap();
    let page = dir.join("spec.html");
    let out = skopos(&[
        "render",
        &new,
        "--html",
        "--css",
        css.to_str().unwrap(),
        "-o",
        page.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let html = fs::read_to_string(&page).unwrap();
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("--sk-ink"));
    assert!(html.contains(":root { --sk-accent: #e8512f; }"));
    assert!(html.contains("id=\"FR4\""));

    let out = skopos(&["render", &new, "--html", "--fragment"]);
    let frag = String::from_utf8(out.stdout).unwrap();
    assert!(frag.starts_with("<article class=\"sk-doc\""), "{frag}");

    // --no-style needs --html.
    assert_eq!(
        skopos(&["render", &new, "--no-style"]).status.code(),
        Some(2)
    );
}

#[test]
fn history_and_trace_read_versions_in_any_order_and_format() {
    let case = conformance().join("history/01-three-versions");
    let dir = temp_dir("history");
    let md = dir.join("v2.md").display().to_string();
    let v2 = case.join("v2.json").display().to_string();
    assert!(skopos(&["convert", &v2, "--to", "markdown", "-o", &md])
        .status
        .success());
    let v1 = case.join("v1.json").display().to_string();
    let v3 = case.join("v3.json").display().to_string();

    let out = skopos(&["history", &v3, &md, &v1]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("  version 3  final  2026-11-13  3 items\n    added      FR3"),
        "{text}"
    );
    assert!(text.contains("    superseded FR1  by FR3\n"), "{text}");
    assert!(
        text.contains("In force now\n  pa_4Hs8Lm2Qx6Vr9Tc3@3\n    G1 "),
        "{text}"
    );

    let text =
        String::from_utf8(skopos(&["history", "--since", "2", &v1, &md, &v3]).stdout).unwrap();
    assert!(!text.contains("version 2"), "{text}");
    assert!(text.contains("version 3"), "{text}");

    let json = stdout_json(&skopos(&["history", "--json", &v1, &md, &v3]));
    assert_eq!(json["chains"][0]["versions"].as_array().unwrap().len(), 3);
    let fr1 = json["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "FR1")
        .unwrap();
    assert_eq!(fr1["state"], "superseded");

    let out = skopos(&["trace", "pa_4Hs8Lm2Qx6Vr9Tc3@1#FR1", &v1, &md, &v3]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("now: superseded by pa_4Hs8Lm2Qx6Vr9Tc3@3#FR3"),
        "{text}"
    );
    assert!(text.contains("detail: A warning was not enough"), "{text}");

    let out = skopos(&["trace", "FR9", &v1, &v3]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no document has the item FR9"));
}

#[test]
fn merge_conflicts_and_resolve() {
    let case = conformance().join("merge/02-edit-edit");
    let path = |f: &str| case.join(f).display().to_string();
    let dir = temp_dir("merge");
    let out_file = dir.join("merged.skopos.yaml").display().to_string();

    let out = skopos(&[
        "merge",
        &path("main.json"),
        &path("other.json"),
        "--base",
        &path("base.json"),
        "-o",
        &out_file,
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("1 conflict:\n  FR1 or FR3: text\n"));
    let text = fs::read_to_string(&out_file).unwrap();
    assert!(
        text.starts_with("$schema: "),
        "the -o file decides the format: {text}"
    );
    assert!(skopos(&["check", &out_file]).status.success());

    let out = skopos(&["conflicts", &out_file]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "FR1 or FR3: text\n");

    assert_eq!(skopos(&["resolve", &out_file, "G1"]).status.code(), Some(1));
    let out = skopos(&["resolve", &out_file, "FR1"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(skopos(&["conflicts", &out_file]).status.success());
    assert!(skopos(&["check", &out_file]).status.success());

    let drafts = conformance().join("merge/05-two-drafts");
    let (a, b) = (
        drafts.join("main.json").display().to_string(),
        drafts.join("other.json").display().to_string(),
    );
    let json = stdout_json(&skopos(&["merge", "--json", &a, &b]));
    assert_eq!(json["pairs"][1]["similarity"], 96);
    let json = stdout_json(&skopos(&["merge", "--json", "--pair", "G1=G1", &a, &b]));
    assert_eq!(json["conflicts"], serde_json::json!([]));
    assert_eq!(
        skopos(&["merge", "--pair", "G1", &a, &b]).status.code(),
        Some(1)
    );
}

#[test]
fn export_with_force_removes_files_of_an_earlier_export() {
    let dir = temp_dir("export-stale");
    let root = dir.to_str().unwrap();
    let full = valid("spec-all-types-v3.json");
    let args = |doc: &str| {
        vec![
            "export".to_string(),
            doc.to_string(),
            "--to".to_string(),
            "openspec".to_string(),
            "-o".to_string(),
            root.to_string(),
            "--name".to_string(),
            "seats".to_string(),
        ]
    };
    let run = |a: Vec<String>| skopos(&a.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(run(args(&full)).status.success());
    let change = dir.join("openspec/changes/seats-v3");
    assert!(change.join("specs/seats/spec.md").exists());

    // The next version has no requirements and no design items.
    let mut doc: Value = serde_json::from_str(&fs::read_to_string(&full).unwrap()).unwrap();
    doc["items"] = json!([{"id": "G2", "type": "goal", "text": "Why.", "status": "accepted"}]);
    let next = dir.join("next.json");
    fs::write(&next, serde_json::to_string(&doc).unwrap()).unwrap();
    let next = next.to_str().unwrap().to_string();

    let out = run(args(&next));
    assert_eq!(out.status.code(), Some(1), "refuses without --force");
    assert!(String::from_utf8_lossy(&out.stderr).contains("left over from an earlier export"));

    let mut forced = args(&next);
    forced.push("--force".to_string());
    let out = run(forced);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!change.join("design.md").exists());
    assert!(
        !change.join("specs").exists(),
        "OpenSpec counts any file under specs/"
    );
    let meta = fs::read_to_string(change.join(".openspec.yaml")).unwrap();
    assert!(meta.contains("skip_specs: true"), "{meta}");
}

#[test]
fn export_to_speckit_names_the_feature_json_setting() {
    let dir = temp_dir("export-speckit-hint");
    let out = skopos(&[
        "export",
        &valid("minimal-draft.json"),
        "--to",
        "speckit",
        "-o",
        dir.to_str().unwrap(),
    ]);
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(".specify/feature.json"), "{stderr}");
    assert!(
        !dir.join(".specify").exists(),
        "the tool does not change Spec Kit state"
    );
}

#[test]
fn export_and_diff_read_markdown() {
    let md = conformance()
        .join("markdown/round-trip/01-all-item-types/document.md")
        .display()
        .to_string();
    let json = conformance()
        .join("markdown/round-trip/01-all-item-types/document.json")
        .display()
        .to_string();
    let dir = temp_dir("export-markdown");
    let out = skopos(&["export", &md, "--to", "kiro", "-o", dir.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // The Markdown file and its JSON contain the same document.
    let out = skopos(&["diff", &json, &md]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).ends_with("no changes\n"));
}

/// Copies a folder and everything in it.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_tree(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

/// A project with the OpenSpec specs that the real OpenSpec CLI wrote after
/// it archived the export of version `v`.
fn openspec_project(name: &str, v: u32) -> PathBuf {
    let dir = temp_dir(name);
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../skopos-core/tests/fixtures/openspec/after-v{v}"));
    copy_tree(&fixture, &dir);
    dir
}

#[test]
fn export_to_openspec_reads_the_specs_of_earlier_exports() {
    let dir = openspec_project("openspec-reexport", 4);
    let root = dir.to_str().unwrap();
    let out = skopos(&[
        "export",
        &fixture("spec-v5.json"),
        "--to",
        "openspec",
        "-o",
        root,
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let change = dir.join("openspec/changes/spec-seat-limits-on-plan-changes-v5");
    let delta = fs::read_to_string(change.join("specs/seat-limits/spec.md")).unwrap();
    assert!(
        delta.contains("## ADDED Requirements\n\n### Requirement: FR6 - "),
        "{delta}"
    );
    assert!(delta.contains("## REMOVED Requirements"), "{delta}");
    assert!(!change.join("specs/notifications").exists());
}

#[test]
fn export_to_openspec_refuses_while_an_earlier_export_is_open() {
    let dir = openspec_project("openspec-open-change", 3);
    let root = dir.to_str().unwrap();
    let v4 = skopos(&[
        "export",
        &fixture("spec-v4.json"),
        "--to",
        "openspec",
        "-o",
        root,
    ]);
    assert!(
        v4.status.success(),
        "{}",
        String::from_utf8_lossy(&v4.stderr)
    );

    // v4 is not archived, so v5 must wait.
    let v5 = skopos(&[
        "export",
        &fixture("spec-v5.json"),
        "--to",
        "openspec",
        "-o",
        root,
    ]);
    assert_eq!(v5.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&v5.stderr);
    assert!(
        stderr.contains("openspec archive spec-seat-limits-on-plan-changes-v4"),
        "{stderr}"
    );
    assert!(!dir
        .join("openspec/changes/spec-seat-limits-on-plan-changes-v5")
        .exists());
}

#[test]
fn export_to_openspec_warns_about_a_hand_edit() {
    let dir = openspec_project("openspec-hand-edit", 4);
    let spec = dir.join("openspec/specs/seat-limits/spec.md");
    let text = fs::read_to_string(&spec).unwrap();
    fs::write(
        &spec,
        text.replace(
            "The change is blocked.",
            "The change is blocked and logged.",
        ),
    )
    .unwrap();
    let out = skopos(&[
        "export",
        &fixture("spec-v5.json"),
        "--to",
        "openspec",
        "-o",
        dir.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("warning: openspec/specs/seat-limits/spec.md:"),
        "{stderr}"
    );
    assert!(
        stderr.contains("(FR4) changed after it was exported"),
        "{stderr}"
    );
}

#[test]
fn compact_writes_valid_drafts() {
    let case = conformance().join("history/02-hand-over");
    let dir = temp_dir("compact");
    let files = [
        case.join("first-team.json"),
        case.join("second-team.json"),
        conformance().join("valid/glossary-v1.json"),
    ];
    let mut args: Vec<String> = vec!["compact".into(), "--out".into(), dir.display().to_string()];
    args.extend(files.iter().map(|f| f.display().to_string()));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = skopos(&args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("left out: 2 (rejected 1, superseded 1)"));
    for kind in ["spec", "glossary"] {
        let path = dir
            .join(format!("{kind}.skopos.json"))
            .display()
            .to_string();
        assert!(skopos(&["check", &path]).status.success(), "{kind} draft");
    }
    let archive = dir.join("archive.skopos.jsonl.zst");
    assert!(
        archive.is_file(),
        "compact --out writes archive.skopos.jsonl.zst"
    );

    // Search the compacted spec alongside the zstd archive: current items show
    // as [current], archived-only items show as [archive].
    let spec_draft = dir.join("spec.skopos.json").display().to_string();
    let archive_str = archive.display().to_string();
    let search_out = skopos(&["search", "count", &spec_draft, &archive_str]);
    assert!(
        search_out.status.success(),
        "{}",
        String::from_utf8_lossy(&search_out.stderr)
    );
    let search_text = String::from_utf8_lossy(&search_out.stdout);
    assert!(search_text.contains("[current] "), "{search_text}");
    assert!(search_text.contains("[archive] "), "{search_text}");

    // Search JSON output matches SearchResult shape.
    let search_json = stdout_json(&skopos(&["search", "--json", "nightly", &archive_str]));
    assert!(
        !search_json["hits"].as_array().unwrap().is_empty(),
        "{search_json}"
    );
    assert_eq!(search_json["hits"][0]["source"], "archive");

    // Custom --archive path works even without --out.
    let custom_archive = dir.join("custom/history.skopos.jsonl.zst");
    let custom_out = skopos(&[
        "compact",
        "--archive",
        &custom_archive.display().to_string(),
        &case.join("first-team.json").display().to_string(),
    ]);
    assert!(
        custom_out.status.success(),
        "{}",
        String::from_utf8_lossy(&custom_out.stderr)
    );
    assert!(custom_archive.is_file());

    // Search with no matches prints "No matches." and exits 0.
    let empty_out = skopos(&["search", "zzznomatchzzz", &archive_str]);
    assert!(empty_out.status.success());
    assert_eq!(String::from_utf8_lossy(&empty_out.stdout), "No matches.\n");

    // Cross-area supersession via --context leaves out the superseded item
    // without folding the context file into the output.
    let ctx_out = skopos(&[
        "compact",
        &case.join("first-team.json").display().to_string(),
        "--context",
        &case.join("second-team.json").display().to_string(),
        "--json",
    ]);
    assert!(
        ctx_out.status.success(),
        "{}",
        String::from_utf8_lossy(&ctx_out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&ctx_out.stdout).unwrap();
    assert_eq!(parsed["drafts"].as_array().unwrap().len(), 1);
    assert_eq!(parsed["drafts"][0]["new_artifact"], false);
    assert_eq!(parsed["left_out"][0]["reason"], "superseded");
}

#[test]
fn check_composable_flags_folders_and_multi_file_conflicts() {
    let dir = temp_dir("check-all");
    let sub = dir.join("billing");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir_all(dir.join(".git")).unwrap();

    // Non-skopos file and .git/ file must be ignored by folder walks.
    fs::write(dir.join("notes.json"), "{not valid").unwrap();
    fs::write(dir.join(".git/ignored.skopos.json"), "{not valid").unwrap();

    // 1. Unformatted file with missing IDs and unresolved participant name.
    let unformatted = sub.join("intent.skopos.yaml");
    fs::write(
        &unformatted,
        r#"title: Downgrades
$schema: https://openskopos.org/schema/artifact/0.3.json
version: 1
kind: intent
status: draft
participants:
- name: Mateo
  kind: human
decider: Mateo
items:
- type: goal
  text: Keep seats safe.
  status: accepted
created_at: "2026-11-30T09:00:00Z"
"#,
    )
    .unwrap();

    // 2. Valid merged file with an open conflict.
    let conflicted = sub.join("merged.skopos.json");
    fs::copy(
        conformance().join("merge/02-edit-edit/expected.json"),
        &conflicted,
    )
    .unwrap();

    // `skopos check --all <dir>` catches missing IDs, formatting, and open conflicts in one pass.
    let out = skopos(&["check", "--all", dir.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("[ids]"), "{text}");
    assert!(text.contains("[formatting]"), "{text}");
    assert!(text.contains("[open-conflict]"), "{text}");

    // `skopos conflicts <dir>` scans the folder without needing a shell loop.
    let conf_out = skopos(&["conflicts", dir.to_str().unwrap()]);
    assert_eq!(conf_out.status.code(), Some(1));
    let conf_text = String::from_utf8_lossy(&conf_out.stdout);
    assert!(
        conf_text.contains("merged.skopos.json: FR1 or FR3: text"),
        "{conf_text}"
    );

    // `skopos check --fmt --ids --fix <dir>` fixes IDs and formats in one pass.
    let fix_out = skopos(&["check", "--fmt", "--ids", "--fix", dir.to_str().unwrap()]);
    assert!(
        fix_out.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&fix_out.stdout),
        String::from_utf8_lossy(&fix_out.stderr)
    );

    // Formatting and IDs are now clean, while `--all` still flags the open conflict.
    assert!(skopos(&["check", "--fmt", "--ids", dir.to_str().unwrap()])
        .status
        .success());
    assert_eq!(
        skopos(&["check", "--all", dir.to_str().unwrap()])
            .status
            .code(),
        Some(1)
    );

    // Resolve the conflict, then `skopos check --all <dir>` passes cleanly.
    assert!(skopos(&["resolve", conflicted.to_str().unwrap(), "FR1"])
        .status
        .success());
    let clean = skopos(&["check", "--all", dir.to_str().unwrap()]);
    assert!(
        clean.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&clean.stdout),
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(skopos(&["conflicts", dir.to_str().unwrap()])
        .status
        .success());

    // `skopos search <query> <dir>` recursively finds the `.skopos.*` files too.
    let search_out = skopos(&["search", "seats", dir.to_str().unwrap()]);
    assert!(search_out.status.success());
    assert!(
        String::from_utf8_lossy(&search_out.stdout).contains("[current] "),
        "{}",
        String::from_utf8_lossy(&search_out.stdout)
    );
}

fn run_ok(args: &[&str]) -> String {
    let out = skopos(args);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn items_change_by_id_without_editing_the_file() {
    let dir = temp_dir("items-by-id");
    let file = dir.join("intent.json");
    fs::copy(
        conformance().join("valid/intent-lock-intent-v2.json"),
        &file,
    )
    .unwrap();
    let f = file.to_str().unwrap();

    assert_eq!(run_ok(&["list", f, "--open"]).lines().count(), 1);
    let decision = run_ok(&[
        "add",
        f,
        "--type",
        "decision",
        "--text",
        "Downgrade annual plans at the end of the year.",
        "--status",
        "accepted",
        "--ref",
        "resolves:Q1",
        "--set",
        "rationale=No refunds.",
    ]);
    assert_eq!(decision.trim(), "D2");
    assert_eq!(run_ok(&["list", f, "--open"]), "");
    let shown = stdout_json(&skopos(&["show", f, "Q1", "--json"]));
    assert_eq!(shown[0]["linked_from"][0]["id"], "D2");
    assert_eq!(shown[0]["linked_from"][0]["rel"], "resolves");

    // A change that breaks the document, or changes the type, writes nothing.
    let before = fs::read(&file).unwrap();
    for bad in [["--status", "maybe"], ["--set", "type=requirement"]] {
        let out = skopos(&["edit", f, "D2", bad[0], bad[1]]);
        assert!(!out.status.success());
        assert_eq!(fs::read(&file).unwrap(), before);
    }

    run_ok(&[
        "edit",
        f,
        "D2",
        "--set",
        "rationale=",
        "--unref",
        "resolves:Q1",
    ]);
    let d2 = stdout_json(&skopos(&["show", f, "D2", "--json"]));
    assert!(d2[0]["item"].get("rationale").is_none());
    assert!(d2[0]["item"].get("refs").is_none());

    let new = run_ok(&[
        "supersede",
        f,
        "D2",
        "--text",
        "Refund annual plans monthly.",
    ]);
    assert_eq!(new.trim(), "D3");
    assert!(!skopos(&["show", f, "D2"]).status.success());
    let d3 = stdout_json(&skopos(&["show", f, "D3", "--json"]));
    assert_eq!(d3[0]["item"]["status"], "accepted");
    assert_eq!(d3[0]["item"]["type"], "decision");
    assert_eq!(
        d3[0]["links_to"][0],
        json!({"id": "D2", "rel": "supersedes"})
    );
    run_ok(&["check", f]);
}

#[test]
fn a_change_to_a_final_document_goes_to_its_next_version_file() {
    let dir = temp_dir("final-next-version");
    let rules = conformance().join("valid/agent-rules.skopos.yaml");
    let args = |f: &str| {
        [
            "add",
            f,
            "--type",
            "open_question",
            "--text",
            "Who owns this?",
        ]
        .map(str::to_string)
    };
    let run = |a: &[String]| skopos(&a.iter().map(String::as_str).collect::<Vec<_>>());

    // A name with no version: nothing is written, and the error names a file.
    let plain = dir.join("rules.skopos.yaml");
    fs::copy(&rules, &plain).unwrap();
    let out = run(&args(plain.to_str().unwrap()));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("-o "));
    assert_eq!(fs::read(&plain).unwrap(), fs::read(&rules).unwrap());

    // rules-v1 goes to rules-v2, and v1 does not change.
    let v1 = dir.join("rules-v1.skopos.yaml");
    fs::copy(&rules, &v1).unwrap();
    let out = run(&args(v1.to_str().unwrap()));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "Q1");
    assert_eq!(fs::read(&v1).unwrap(), fs::read(&rules).unwrap());
    let v2 = dir.join("rules-v2.skopos.yaml");
    let doc = stdout_json(&skopos(&["convert", v2.to_str().unwrap(), "--to", "json"]));
    assert_eq!(doc["version"], 2);
    assert_eq!(doc["status"], "draft");
    assert_eq!(doc["parents"][0]["rel"], "previous_version");
    assert_eq!(
        doc["items"].as_array().unwrap().last().unwrap()["status"],
        "proposed"
    );

    // A change that changes nothing writes no file, and -o can never
    // point back at the final file.
    let v1s = v1.to_str().unwrap();
    let v3 = dir.join("rules-v3.skopos.yaml");
    run_ok(&[
        "edit",
        v1s,
        "C1",
        "--status",
        "accepted",
        "-o",
        v3.to_str().unwrap(),
    ]);
    assert!(!v3.exists());
    assert!(
        !run(&[&args(v1s)[..], &["-o".to_string(), v1s.to_string()]].concat())
            .status
            .success()
    );
    assert_eq!(fs::read(&v1).unwrap(), fs::read(&rules).unwrap());

    // rules-v2 is never written over: give -o.
    let before = fs::read(&v2).unwrap();
    assert!(!run(&args(v1.to_str().unwrap())).status.success());
    assert_eq!(fs::read(&v2).unwrap(), before);
    let other = dir.join("other.skopos.yaml");
    let mut a = args(v1.to_str().unwrap()).to_vec();
    a.extend(["-o".to_string(), other.display().to_string()]);
    assert!(run(&a).status.success());
    assert!(other.exists());
}

#[test]
fn open_lists_only_questions_that_are_not_settled() {
    let dir = temp_dir("open-questions");
    let file = dir.join("intent.json");
    fs::copy(
        conformance().join("valid/intent-lock-intent-v2.json"),
        &file,
    )
    .unwrap();
    let f = file.to_str().unwrap();
    let open = |f: &str| -> Vec<String> {
        run_ok(&["list", f, "--open"])
            .lines()
            .map(|l| l.split(' ').next().unwrap().to_string())
            .collect()
    };
    // A blank answer, or a proposed decision that resolves it, leaves Q1 open.
    run_ok(&["edit", f, "Q1", "--set", "answer=  "]);
    run_ok(&[
        "add",
        f,
        "--type",
        "decision",
        "--text",
        "End of year.",
        "--ref",
        "resolves:Q1",
    ]);
    assert_eq!(open(f), ["Q1"]);
    run_ok(&["edit", f, "D2", "--status", "accepted"]);
    assert!(open(f).is_empty());
    // A ref with no rel is relates_to, and --unref removes it.
    run_ok(&["edit", f, "D2", "--set", r#"refs=[{"item":"Q1"}]"#]);
    run_ok(&["edit", f, "D2", "--unref", "relates_to:Q1"]);
    let d2 = stdout_json(&skopos(&["show", f, "D2", "--json"]));
    assert!(d2[0]["item"].get("refs").is_none(), "{d2}");
    // A field given twice, or a typo in a filter, is an error.
    for args in [
        &[
            "add",
            f,
            "--type",
            "decision",
            "--text",
            "X.",
            "--set",
            "type=risk",
        ][..],
        &["edit", f, "D2", "--set", "refs=[]", "--ref", "refines:G1"],
        &[
            "add",
            f,
            "--item",
            r#"{"type":"decision","text":"X."}"#,
            "--status",
            "accepted",
        ],
        &["list", f, "--type", "req"],
    ] {
        assert!(!skopos(args).status.success(), "{args:?}");
    }
}

#[test]
fn a_markdown_file_changes_only_if_no_text_is_lost() {
    let dir = temp_dir("markdown-change");
    let md = dir.join("INTENT.md");
    let source = conformance().join("valid/intent-lock-intent-v2.json");
    run_ok(&[
        "convert",
        source.to_str().unwrap(),
        "--to",
        "markdown",
        "-o",
        md.to_str().unwrap(),
    ]);
    let f = md.to_str().unwrap();

    // A file as skopos writes it, or with another layout, changes.
    // A new item with no ID changes id_counters, and the writer leaves out
    // status: accepted. Neither is a loss.
    let text = fs::read_to_string(&md)
        .unwrap()
        .replace("- G1:", "* G1:")
        .replace(
            "## Requirements\n\n",
            "## Requirements\n\n- new: Admins get an email.\n  - status: accepted\n",
        );
    fs::write(&md, text).unwrap();
    let add = [
        "add",
        f,
        "--type",
        "decision",
        "--text",
        "End of year.",
        "--status",
        "accepted",
        "--ref",
        "resolves:Q1",
    ];
    assert_eq!(run_ok(&add).trim(), "D2");
    assert_eq!(run_ok(&["list", f, "--open"]), "");
    assert!(run_ok(&["list", f, "--type", "requirement"]).contains("FR2 accepted"));

    // A note that the reader ignores would be lost: nothing is written,
    // unless --force.
    let text = fs::read_to_string(&md)
        .unwrap()
        .replace("## Goals\n", "## Goals\n\nNote from Monday.\n");
    fs::write(&md, &text).unwrap();
    let edit = ["edit", f, "D2", "--status", "rejected"];
    let out = skopos(&edit);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("line"));
    assert_eq!(fs::read_to_string(&md).unwrap(), text);
    run_ok(&[&edit[..], &["--force"]].concat());
    assert!(!fs::read_to_string(&md)
        .unwrap()
        .contains("Note from Monday"));
    let d2 = stdout_json(&skopos(&["show", f, "D2", "--json"]));
    assert_eq!(d2[0]["item"]["status"], "rejected");

    // A heading that the reader skips without a warning is lost too.
    let text = fs::read_to_string(&md)
        .unwrap()
        .replace("## Goals\n", "## Goals\n\n### Billing\n");
    fs::write(&md, &text).unwrap();
    let out = skopos(&edit);
    assert!(!out.status.success());
    assert_eq!(fs::read_to_string(&md).unwrap(), text);

    // A final Markdown file goes to its next version file.
    let v1 = dir.join("glossary-v1.md");
    let glossary = conformance().join("valid/glossary-v1.json");
    run_ok(&[
        "convert",
        glossary.to_str().unwrap(),
        "--to",
        "markdown",
        "-o",
        v1.to_str().unwrap(),
    ]);
    let before = fs::read(&v1).unwrap();
    run_ok(&[
        "add",
        v1.to_str().unwrap(),
        "--type",
        "open_question",
        "--text",
        "Who?",
    ]);
    assert_eq!(fs::read(&v1).unwrap(), before);
    let v2 = dir.join("glossary-v2.md");
    let doc = stdout_json(&skopos(&["convert", v2.to_str().unwrap(), "--to", "json"]));
    assert_eq!(doc["version"], 2);
    assert_eq!(doc["status"], "draft");
}
