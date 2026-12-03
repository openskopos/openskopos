# Changelog

This changelog lists what each version of OpenSkopos added, changed and
removed: the format, the `skopos` tool, the Rust crates and the npm packages.
They all have one version number (see "Versions" in
[CONTRIBUTING.md](CONTRIBUTING.md)). [spec/CHANGELOG.md](spec/CHANGELOG.md)
gives more detail about each format version.

Each version has the sections Added, Changed and Removed. A section with
nothing in it is left out. A fix release, such as 0.2.1, adds its changes to
the section of its version.

## 0.3

The tools read and write format 0.3. They still read documents of formats 0.1
and 0.2.

### Added

- Format 0.3. It adds the `replaces` parent `rel` for compaction and merge,
  the `carried` item state in section 8.3 (reading a history), backward
  supersession tracking along `derived_from` chains, and conformance cases for
  compacted histories in the [specification](spec/0.3/README.md).
- `skopos compact` folds accumulated versions and parallel artifacts in an
  area into one draft per kind plus a glossary for shared terms, and writes a
  Zstandard-compressed archive (`archive.skopos.jsonl.zst`, or `--archive`).
  It preserves traceability with `replaces` parents and `derived_from` refs,
  rewrites cross-artifact refs, deduplicates terms, and supports `--context`
  for supersessions from other areas.
- `skopos search` searches current documents (JSON, YAML, Markdown) and
  compressed `.skopos.jsonl.zst` archives together, tagging each hit
  `[current]` or `[archive]` and noting stale or removed matches.
- `skopos-core` has the new modules `compact` and `search` (including
  `encode_archive` and `SearchResult::to_text`). `@openskopos/core` has the
  new functions `compact`, `compactText`, `encodeArchive`, `search`,
  `searchText`, `searchArchive`, and `searchArchiveText`.
- The [OpenSkopos Guide](docs/guide/README.md) on the site walks through the
  format and tools step by step.
- `skopos show`, `list`, `add`, `edit` and `supersede` read and change the
  items of a document by ID, so people and agents never need to open the JSON
  or YAML. `show` gives an item with the items it links to and the items that
  link to it. `list` filters by `--type`, `--status` and `--open`. `add` and
  `supersede` give the new item the next free ID and print it. A change is
  written only if the whole document has no problem. They work on JSON, YAML
  and Markdown files. A Markdown file is not changed if writing it again
  would lose text, such as a note outside an item, unless `--force` is given.
  A `final` document never
  changes: the change is its next version, as a draft, in
  `<name>-v<N+1>.<ext>` when the file is `<name>-v<N>.<ext>` and the next file
  does not exist yet, or in the file of `-o`. `skopos-core` has the new module `edit` (fix release
  0.3.3).

### Changed

- The tools write the `$schema` URL of format 0.3 in new documents.
- `skopos check` accepts folders recursively (skipping `.git`, `node_modules`,
  and `target`) and composable flags `--fmt`, `--ids`, `--conflicts`, and
  `--all` (and `--fix` applies ID and formatting fixes too). `skopos fmt`,
  `skopos ids`, `skopos conflicts`, and `skopos search` also accept folders,
  and `skopos conflicts` accepts multiple files.
- `skopos ids` also assigns a missing document `id` (reusing
  `previous_version.artifact` when present), assigns sequential `P1`, `P2`, ...
  IDs to participants, and resolves unambiguous participant names in
  `decider`, `owner`, `approver`, `proposed_by`, `decided_by`,
  `resolution.decided_by`, and `evidence[].speaker`.
- `skopos history` orders artifact chains in linear time with Kahn's algorithm.
- `skopos compact` keeps the items of a replaced artifact that `skopos
  history` still shows in force or proposed, because the replacing artifact
  neither carries nor supersedes them. Before, it dropped every item of an
  artifact with a `replaces` parent pointing to it, with no warning. Such an
  artifact never gets a new version: its current items fold into a new
  artifact with the other artifacts of its kind (fix release 0.3.1).
- `skopos search` gives each hit its state from the history of all the
  documents and archives given, so search and `skopos history` agree. Before,
  it showed only the item's own `status`, so an item that another artifact
  supersedes, or that a compaction carries, showed as `accepted`. The text
  output adds the state, such as `(accepted, superseded by ...)`.
  `search::Hit` and the `SearchHit` type of `@openskopos/core` have the new
  fields `state` and `superseded_by`. Code that builds a `Hit` must set them
  (fix release 0.3.2).
- `skopos-core` has the new types `search::TwoPassSearch` and
  `search::HistoryPass`. They read archives twice and keep only what the
  states of the hits need. `skopos search` and the search functions of
  `@openskopos/core` use them. `skopos history` and `search` get item states
  from the same code, and the output of `skopos history` does not change
  (fix release 0.3.2).
- The one-pass search functions of `skopos-core` (`search::Search`,
  `search_archive`, `search_lines` and `search_all`) still read archives once,
  but they now read every archive line for the states of the hits. On a large
  archive they take more time and memory than in 0.3.1: with 30,000
  documents, about 0.7 s and 31 MB instead of 0.4 s and 17 MB. Use
  `TwoPassSearch` when the archive can be read twice (fix release 0.3.2).
- A search hit has the `status`, `text` and `version` of the last version
  that has the item, also when the archive lines are not in version order.
  Before, it could show an older version when two newer versions came first.
  A hit is no longer given for an item that is only in a document that
  another document of the same artifact version overrules (fix release
  0.3.2).
- `skopos search` reads an archived document whose version is written as a
  whole number with a fraction, such as `2.0`, as `skopos history` does.
  Before, it stopped with an error when the query matched such a document.
  When the same artifact version is both current and archived, the current
  one counts in both search and history (fix release 0.3.2).
- `skopos merge` with `--base` pairs items that both sides added with the same
  content, apart from `id` and `refs`, as one item. Before, each side's copy
  got its own ID and the two were marked as a conflict. Refs merge as a set
  against the base: each side's added and removed refs are kept, and refs
  never cause a conflict. Two added items are one item only if they
  supersede, resolve or criticize the same items of the base (fix release
  0.3.3).
- `skopos merge` with `--base` reports a conflict when both documents
  supersede the same item of the base in different ways, also with more than
  one item or with an item that a document already had. Before, the new
  items came into the result as `accepted`, with no conflict, so the result
  had two decisions in force for one item. A conflict between a change and a
  supersede now includes every superseding item too; before, only the first
  one was in it. All items involved are `proposed`, and each item of the
  other document has a `contradicts` ref to each item of main that it
  conflicts with. When a document marks an item that both documents have as
  the replacement, the version of that item in the other document comes in
  as a new item, so the item survives whichever side wins. A ref of the other
  document to an item of the base that neither document has any more keeps
  its ID; before, it pointed into the other document, which does not have
  that item. Section 8.4 of the specification says this in rules 5 and 6
  (fix release 0.3.4).
- `skopos resolve` accepts every item on the side of the given item and
  rejects the items of the other side when a conflict has more than one item
  on a side. `merge::Resolved` and the result of `resolve` in
  `@openskopos/core` have the new fields `also_accepted` and `also_rejected`
  (fix release 0.3.4).
- `skopos-core`: `model::ParentRel` has the new variant `Replaces`,
  `history::ItemState` has the new variant `Carried`, and `IdReport` has the
  new fields `artifact_id`, `participants`, and `participant_refs`.

## 0.2

The tools read and write format 0.2. They still read documents of format 0.1.

### Added

- Format 0.2. It has no breaking change from 0.1. It adds the informative
  sections 8.3 (reading a history) and 8.4 (merging two documents) to the
  [specification](spec/0.2/README.md), and conformance cases for both.
- `skopos history` reads versions of one or more artifacts, in any order,
  and shows what each version decided and the items in force now.
  `skopos trace` shows the life of one item across versions and artifacts.
- `skopos merge` merges two documents into the next version of one of them.
  A conflict stays a valid document: both items are `proposed`, with a
  `contradicts` ref. `skopos conflicts` lists the open conflicts, and
  `skopos resolve` accepts one item of a pair and rejects the other.
- `skopos render` shows a document for people, as text in the terminal or
  as an HTML page, and with `--previous` marks what changed. The HTML is
  styled with CSS custom properties (see [docs/render.md](docs/render.md)).
- Each problem from `skopos check` has a hint that says what to do. Problems
  with a certain fix, such as a low ID counter or a duplicate item ID, also
  have a fix, and `skopos check --fix` applies them.
- `skopos diff` gives the changed words of each changed item.
- `skopos-core` has the new modules `history`, `merge`, `render`, `fix` and
  `words`. `@openskopos/core` has the new functions `history`, `trace`,
  `merge`, `conflicts`, `resolve`, `renderHtml`, `renderTerminal`,
  `stylesheet`, `applyFix`, `fixAll` and `wordDiff`, and the text versions
  of history, trace and merge.
- The [tools](https://openskopos.org/tools/) on the site check, write,
  compare and merge documents in the browser.

### Changed

- The tools write the `$schema` URL of format 0.2 in new documents.
- `skopos-core`: `Problem` has the new fields `hint` and `fix`, and
  `diff::ChangedItem` has the new fields `text_spans` and `field_spans`.
  Code that builds these structs must set the new fields.

### Removed

- `skopos-core`: `Problem` no longer implements `Hash`.

## 0.1

The first version. The tools read and write format 0.1.

### Added

- Format 0.1: the envelope, twelve item types, stable item IDs, versions,
  a Markdown format and glossaries.
- The `skopos` command line tool, with the commands `check`, `fmt`,
  `convert`, `import`, `ids`, `export` and `diff`. It reads and writes JSON,
  YAML and Markdown.
- Binaries for macOS, Linux and Windows, install scripts for the shell and
  PowerShell, and the Homebrew formula `openskopos/tap/skopos`.
- The Rust crates `skopos-core` and `skopos` on crates.io.
- The npm packages `@openskopos/core` and `@openskopos/cli`.
