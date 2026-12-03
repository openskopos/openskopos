# skopos-core

`skopos-core` is the reference implementation of the
[OpenSkopos](https://github.com/openskopos/openskopos) format 0.3 in Rust. It
reads, checks and writes documents.

All functions are pure. Their inputs are strings or `serde_json::Value`
values, and they return strings or values. The crate does not read files and
does not use the network. It builds for `wasm32-unknown-unknown`.

## Functions

| Function | What it does |
|---|---|
| `check(&Value) -> Vec<Problem>` | Finds all problems in a document, each with a hint, and a fix when the fix is certain. The schema problems are first, then the problems with the rules in section 9 of the specification. If the list is empty, the document is valid. |
| `check_schema`, `check_rules` | Run only the schema checks, or only the section 9 rules. |
| `parse(&str, Format) -> Result<Value, Problem>` | Reads JSON or YAML text. |
| `write(&Value, Format) -> String` | Writes a document as JSON or YAML with the canonical layout. If you parse the text again, you get the same value. |
| `assign_ids(&mut Value) -> Result<IdReport, Vec<Problem>>` | Adds IDs to participants and items that have none, resolves unambiguous participant names, and updates `id_counters` (specification section 7). `assign_ids_with` also generates a missing document `id` using a caller-supplied closure. |
| `parse_item_id(&str)` | Reads an item ID, for example `CR12`, and returns its type and number. |
| `diff::diff(&Value, &Value) -> Diff` | Compares two versions by item ID. The result has the items that were added, changed, dropped and superseded. `Diff::to_text` returns one line for each item. |
| `history::history(&[Value]) -> History` | Reads documents from one or more artifacts, in any order, as one history: the chain of versions of each artifact, what each version changed, and the steps and state of each item (`in force`, `proposed`, `rejected`, `superseded`, `carried`, or `dropped`). A missing version produces a warning. See section 8.3 of the specification. `History::to_text` and `History::trace_text` format it for people. |
| `merge::merge(&Value, &Value, &Options) -> Result<Merge, Problem>` | Merges two documents into the next version of the first one (main), with the other as an input parent. The options are a `base` (the common earlier version), confirmed `pairs` and `now`. A conflict keeps both items as `proposed`, with a `contradicts` ref. See section 8.4 of the specification. `merge::conflicts` lists the open conflicts of a merged document, and `merge::resolve` accepts one item of a pair and rejects the other, or, in a conflict with several items on a side, the items of one side. |
| `compact::compact(&[Value], &Options, &mut dyn FnMut() -> String) -> Result<Compaction, Problem>` | Folds every version of the artifacts of one area into drafts of their current state: one per kind, plus a glossary draft for terms. Options accept `now`, read-only `context` documents from other areas for cross-area supersession, and optional `titles` for new artifacts. The closure provides the ID of each new artifact. Returns the drafts, unchanged kinds, items left out and why, and term conflicts. `Compaction::to_text` writes it for people. |
| `search::Search` / `search::search_all` / `search::search_archive` / `search::encode_archive` | Encodes `.skopos.jsonl.zst` archives and searches current documents and archives as a stream, with a pure-Rust Zstandard codec. Each matching item appears once with its newest known version, whether it lives in `current` or `archive`, and whether the match came from the latest version or an older one. `SearchResult::to_text` formats it for people. |
| `words::word_diff(&str, &str) -> Vec<Span>` | Compares two texts word by word. Each `Span` has an `op` (`same`, `del` or `ins`) and its `text`. `diff` gives these spans for the texts of changed items (`text_spans`, `field_spans`), and `merge` for each conflict (`text_spans`, with `base_text` in a merge with a base). |
| `render::html(&Value, &HtmlOptions) -> String` | Renders a document as semantic HTML with `sk-` class names: a full page with the default stylesheet `render::STYLESHEET`, or only the document element. With `previous`, it marks what changed since an earlier version. See [docs/render.md](../../docs/render.md). |
| `render::terminal(&Value, &TerminalOptions) -> String` | Renders a document as text for a terminal, with or without colors. |
| `export::export(&Value, Tool, &Options) -> Export` | Makes the files of OpenSpec, Kiro or Spec Kit from a document. The result has the files, and the items that the function did not export. See [docs/exporters.md](../../docs/exporters.md). |

A `Problem` has three fields:

| Field | Meaning |
|---|---|
| `path` | The location of the problem, as a JSON Pointer. An empty string is the full document. `/items/3/id` is the `id` of the fourth item. |
| `rule` | The name of the rule in section 9, for example `unique-item-ids`. For a schema problem, `rule` is `None`. |
| `message` | What is wrong, in the words of the schema or the rule. |
| `hint` | One plain sentence for people that says what to do, for example `C1 needs a modality: always, never, ask_first, prefer or avoid.` |
| `fix` | A `Fix` when the fix needs no choice from a person, else `None`. A `Fix` has a `label` and a `patch` of JSON Patch operations (RFC 6902). |

The module `fix` applies fixes: `fix::apply(&Value, &Fix)` applies one, and
`fix::fix_all(&Value)` applies fixes and checks again until no problem has a
fix.

The module `model` has serde types for a valid document, for example
`Document`, `Item` and `ItemType`. Use `check` on the value before you
deserialize it. If a document is not valid, deserialization can fail. The
types keep every field, so a value that goes through `Document` and back comes
out unchanged.

The module `rules` has the names of the four rules in section 9.

## Markdown

The module `markdown` reads and writes Markdown, as section 10 of the
specification says. A Markdown file contains all fields of a document.

| Function | What it does |
|---|---|
| `markdown::write(&Value, &[Value]) -> String` | Writes a document as Markdown. The slice contains other documents. The function copies data from these documents (section 10.7). If the slice is empty, the function copies no data. |
| `markdown::read(&str, Option<&str>) -> Result<(Value, Vec<Warning>), Vec<Error>>` | Reads a Markdown file and returns a document. The second argument is the file name. The function uses it to find the kind (the kind of `INTENT.md` is `intent`). The reader does not need other files. |
| `markdown::next_version(&Value, &Value) -> Value` | Returns the document that you must store after a person edits the Markdown of a stored version (section 10.8). The arguments are the stored version and the document from `read`. |
| `markdown::same_content(&Value, &Value) -> bool` | Compares the content of two documents, as section 10.8 defines it. |

The reader accepts many different ways to write the same data. For example,
it accepts `## Out of scope` for the non-goals and `[FR2]` for an item ID. A
warning tells you that the reader ignored or changed a part of the file, and
continued. An error tells you that the reader cannot make a valid document.
Section 10.6 of the specification lists the two. The reader runs `check` on
the result, so a schema problem is also an error.

A `Warning` has the `line` (the first line is 1) and the `message`. An
`Error` has these fields:

| Field | Meaning |
|---|---|
| `line` | The line in the file. The first line is 1. If the error is about the full file, `line` is `None`. |
| `message` | A description of the problem, and of the correct text. |
| `problem` | For an error from `check`, the `Problem`. |

If the file has no `id` or `created_at`, `read` makes a new random artifact
ID and uses the current time. `next_version` uses the current time for a new
version. To set these values yourself, use `markdown::read_with` and
`markdown::next_version_at`. The WebAssembly build has no clock, so it has
only these two functions.

```rust
use skopos_core::markdown;

let text = std::fs::read_to_string("INTENT.md")?;
match markdown::read(&text, Some("INTENT.md")) {
    Ok((doc, warnings)) => {
        for w in warnings {
            eprintln!("warning: {w}");
        }
        print!("{}", markdown::write(&doc, &[]));
    }
    Err(errors) => {
        for e in errors {
            eprintln!("{e}");
        }
    }
}
```

```rust
use skopos_core::{check, parse, write, Format};

let text = std::fs::read_to_string("intent.skopos.json")?;
let doc = parse(&text, Format::Json)?;
for problem in check(&doc) {
    println!("{problem}");
}
let yaml = write(&doc, Format::Yaml);
```

`check` sees one version at a time, so it cannot enforce the rule that an ID
from an earlier version is never reused for a different item.

## WebAssembly

The schema validator uses `getrandom`. For `wasm32-unknown-unknown`, the crate
enables the `wasm_js` feature of `getrandom`. A build for this target must
also set a compiler flag. The file `.cargo/config.toml` of the repository sets
this flag:

```toml
[target.wasm32-unknown-unknown]
rustflags = ['--cfg', 'getrandom_backend="wasm_js"']
```

If you build the crate for this target in your project, add the same
configuration.

## The schema

The crate contains a copy of `schema/artifact/0.3.json` in
`schema/0.3.json`, so the published crate includes the schema. A test makes sure
that the two files are the same. If you change the schema, copy it again.

## License

[Apache License 2.0](../../LICENSE)
