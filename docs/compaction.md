# Compaction

Over the life of a project, decision records grow fast. A spec collects new
versions, rejected ideas stay in the file, questions get answered, and
assumptions get refuted. Two teams or two agent runs can also write separate
specs for the same area of the product.

After a few months, reading the folder is hard. A new coworker or an AI coding
agent opening the repository must read across many versions and parallel files
just to learn which rules apply today. Deleting old files removes the clutter,
but it destroys the reasons behind past choices and breaks references in
commits, tickets, and code.

Compaction solves this problem. It folds all documents for one area into one
clean current draft for each document kind, plus one glossary draft for terms.
Your team reviews those drafts, resolves any conflicts, and keeps working from
the clean files. The old versions stay unchanged in the archive, every past
decision stays searchable, and every old reference string still traces forward
to where the item lives now.

Compaction writes drafts into an output folder and never moves or deletes your
existing files.

## Why local compaction beats harness compaction

If you want coding agents to make good choices, they need reliable access to
your team's decisions with full history. Loading dozens of old versions into a
session fills the context window quickly. When that happens, the coding harness
runs its own context compaction to summarize the conversation and keep going.

Relying on harness compaction to remember team decisions is risky. A harness
summarizes to save tokens and finish the current task, so nuances, rejected
options, who decided what, and exact replacement links can disappear from the
summary. That summary also disappears when the session ends.

Local `skopos` compaction gives your team a better setup:

- The current rules live in one clean set of files in the repository, so every
  person and every coding agent starts from the same accepted decisions.
- Full history stays intact and searchable in the archive whenever an engineer
  or an agent needs to check why an older decision changed.
- Compaction follows fixed rules and checks every output against the schema.
  Each carried item links back to its source item, so nothing depends on a
  lossy summary.

## When to compact (and when to skip it)

Run compaction when an area has enough history that the current rules are hard
to read quickly:

- A spec has many rejected decisions, answered questions, resolved critiques,
  or refuted assumptions.
- Parallel work left two or more documents of the same kind in one area.
- Terms are spread across several specs and belong in one shared glossary.

Skip compaction while work is still open:

- An artifact in the area still has a `draft` as its latest version. Compaction
  stops with an error until every artifact's latest version is `final`.
- Your documents are small and clear, with one file per kind and little old
  history. Compaction skips unchanged kinds automatically.

## The simplest case: cleaning up one artifact

Start with the most common case. One area has a single spec that went through
three versions. Version 3 still contains a rejected decision (`D1`), an
answered question (`Q1`), and a term (`T1`) next to the current requirements
and open questions.

Running `skopos compact` writes version 4 of the same spec as a draft:

![Version 3 of a spec becomes version 4 of the same artifact, with only the current items and the same item IDs.](images/compaction-continue.svg)

Here is what stays stable:

- The spec keeps its artifact ID, and every kept item keeps its item ID (`FR2`,
  `FR3`, `Q2`). Reference strings in commits, tickets, and code
  (`pa_4Hs8…#FR3`) keep working with no edits.
- The `id_counters` field is set to the highest number used across all
  versions, so removed IDs are never given to new items later.
- In its `parents` list, version 4 adds a `previous_version` entry pointing to
  version 3 and a `replaces` entry pointing to version 3. That `replaces` entry
  tells `skopos history` that version 4 was created by compaction. As a result,
  rejected items keep their `rejected` state in history, answered questions and
  other finished items keep their last state (`in_force` or `proposed`), and
  terms moved to the glossary show as `carried`. None of them appear as
  accidental deletions (`dropped`).

If a single artifact loses no items, gets no new terms, and has no changes,
compaction writes no draft for it and lists it under `unchanged`.

## Folding several documents of the same kind

When parallel sessions or separate teams leave two or more artifacts of the
same kind in one area, compaction folds their current items into a new version 1
draft:

![Two specs fold into a new artifact. Each item gets a new ID and a derived_from ref, and refs between items are rewritten.](images/compaction-fold.svg)

Because items from several artifacts are combined into one new file, compaction
updates the links and metadata automatically:

- Parents: In the new draft's `parents` list, each folded artifact is listed
  with `rel: replaces`. When `skopos history` reads the files, it treats those
  older artifacts as retired and marks their carried items as `carried`.
- Source links: Every carried item gets a new item ID and a `derived_from` ref
  pointing to its original artifact, version, and item ID.
- Updated refs: Links between carried items are updated to point to the new
  artifact and the new item IDs (`FR1` now refines `D2`). Links pointing to
  unchanged artifacts or to artifacts outside the area stay intact.
  `supersedes` links keep pointing to the original superseded item. Other links
  to left-out items are removed.
- Participants: The `participants` lists (`P1`, `P2`, ...) are combined by name
  and kind. Participant IDs in `proposed_by`, `decided_by`, `owner`, `approver`,
  `resolution.decided_by`, and `evidence[].speaker` are remapped to match the
  combined list so people are never mixed up across artifacts.
- Critique targets: If an open critique has a `target` pointing to a carried
  item, its `target` is updated to the new artifact and item ID.

An artifact that another artifact already replaces (a `replaces` parent from a
different artifact) never gets a new version. When it still has items in
force or proposed, because the replacing artifact neither supersedes them nor
carries them with `derived_from`, compaction folds those items into a new
artifact with the other artifacts of its kind, as above. A replaced artifact
with no such items is closed history, and compaction skips it.

## A full area before and after compaction

Put those two behaviors together across an entire area. In the example below,
one area has two specs, an existing glossary, and an intent:

![Before compaction, an area has two specs, a glossary and an intent. After, it has a new spec draft, a glossary draft, and the intent unchanged.](images/compaction-overview.svg)

After compaction:

- The two specs fold into one new spec draft, leaving out rejected, superseded,
  and answered items.
- The existing glossary continues as version 3, keeping its item IDs while
  pulling in the terms from both specs.
- The intent has no items to remove and no terms to move, so it stays unchanged
  with no draft.
- Every old reference string (such as `pa_7Wn3Kd5Pz1Gy8Fb2#D1`) still resolves
  when you run `skopos history` or `skopos trace` across the old and new files.

## What stays and what gets left out

Compaction checks the latest final version of each artifact in the area, and
reads earlier versions you pass so history can verify the full chain. Each item
follows these rules:

| Item state or field | Kept in draft? | Reason in report |
|---|---|---|
| Accepted (`in_force`) or `proposed` | Yes | Carried into the draft |
| `rejected` | No | `rejected` |
| Superseded by an `accepted` item | No | `superseded` |
| Superseded only by a `proposed` item | Yes | Kept until the replacement is accepted |
| `open_question` with `status: accepted` and a non-empty `answer` | No | `answered` |
| `critique` with `resolution.outcome` other than `open` | No | `resolved` |
| `critique` with no `resolution` or `resolution.outcome: open` | Yes | Still open |
| `assumption` with `confirmation: refuted` | No | `refuted` |
| `term` with the same name and definition as another kept term | Merged into one | `duplicate` |

If any artifact's latest version is still a `draft`, compaction stops with an
error and writes no files.

## How terms and conflicts work

Compaction moves every current `term` item from every kind into the glossary
draft. Items that already live in the glossary come first so the glossary keeps
its own item IDs.

- Exact duplicates merge into one term. When two artifacts define `"Seat"` with
  the same definition (ignoring uppercase, lowercase, and outer spaces), one
  term stays in the glossary. If one copy is `accepted` and the other is
  `proposed`, the merged term is `accepted`. Their `aliases`, `code_names`, and
  `evidence` lists are combined, and the kept term carries `derived_from` refs
  to every source so all old references stay traceable.
- Conflicting definitions stay for review. When two artifacts define `"Plan"`
  differently (or give different `detail` text), both stay in the glossary
  draft with `status: proposed`, linked by a `contradicts` ref:

![In the glossary draft, two Plan terms stay as a proposed pair with a contradicts ref, and two identical Seat terms merge into one.](images/compaction-terms.svg)

Resolve term conflicts with the same commands you use after `skopos merge`:

```bash
skopos conflicts compacted/glossary.skopos.json
skopos resolve compacted/glossary.skopos.json T4
```

## Repeated compaction and traceability

You can compact an area again months later. History follows `replaces` entries
in `parents` and `derived_from` refs across every round of compaction:

![A compacts into C, D later supersedes an item of C, and C and D compact into E. Tracing the old item of A shows where it is now.](images/compaction-repeated.svg)

When you run `skopos history` or `skopos trace A#D1` over all five documents:

- Both `A#D1` and `C#D1` report `superseded` by `D@1#D1` and `E@1#D3`.
- Items that were never superseded (such as `A#D2` carried to `C#D2` and then
  `E#D1`) show `carried` on `A` and `C`, and `in force` on `E`.
- Each compacted item links only to its direct previous item (`E` links to `C`,
  and `C` links to `A`), so `derived_from` lists stay short after many rounds
  of compaction.

## Cross-area supersession with `--context`

A decision in one area can supersede a decision in another area. If you compact
only the first area's files, compaction cannot see the superseding item in the
second area.

Pass the other areas' latest files with `--context` so compaction reads their
`supersedes` links without compacting those files:

```bash
skopos compact billing/*.skopos.json \
  --context onboarding/spec.skopos.json \
  --out compacted
```

## Searching current documents and archives

When you run `skopos compact --out compacted`, it also writes
`compacted/archive.skopos.jsonl.zst` containing every compacted input document
compressed with Zstandard (JSON Lines + Zstandard). Pass `--archive PATH` to
write the archive to a custom path.

`skopos search` (and the same streaming API in `skopos-core` and
`@openskopos/core`) searches current documents and compressed archives together:

- Each matching item appears once with its newest known version and status.
- Each hit has `state`, the state of the item in the history of every document
  and archive given, as `skopos history` gives it (`in_force`, `proposed`,
  `rejected`, `superseded`, `carried` or `dropped`), and `superseded_by` when
  other items supersede it. An old item that is still `accepted` in its own
  artifact shows as `superseded` or `carried` after a later artifact or a
  compaction replaces it.
- Each hit is labeled with `source` (`current` or `archive`), with current hits
  listed first.
- If a query matched only an earlier version before the item was edited,
  rejected, or removed, the hit reports `matched_version`, `matched_source`,
  `matched_in_latest: false`, and `removed_in_version` when removed.
- Archives support multi-frame Zstandard files and enforce an 8 MiB window
  limit so browser and WebAssembly readers stay fast and use little memory.

## Using compaction from CLI, Rust, and JavaScript

### CLI

```bash
# Preview the compaction report without writing files
skopos compact billing/*.skopos.json

# Write <kind>.skopos.json drafts and archive.skopos.jsonl.zst into a folder
skopos compact billing/*.skopos.json --out compacted

# Search current documents and the compressed archive together
skopos search "seat limit" billing/spec.skopos.json compacted/archive.skopos.jsonl.zst

# Include read-only context from other areas and emit JSON
skopos compact billing/*.skopos.json --context other/spec.skopos.json --json
```

### Rust (`skopos-core`)

```rust
use std::collections::BTreeMap;
use skopos_core::compact::{compact, Options};
use skopos_core::search::search_all;

let options = Options {
    now: Some("2026-11-28T10:00:00Z".into()),
    context: &other_area_docs,
    titles: BTreeMap::from([("spec".into(), "Billing specification".into())]),
};
let result = compact(&area_docs, &options, &mut || new_random_id())?;
let hits = search_all(&current_docs, [archive_bytes.as_slice()], "seat")?;
```

### JavaScript and WebAssembly (`@openskopos/core`)

```js
import { compact, compactText, search, searchArchive } from "@openskopos/core";

const result = compact(areaDocs, {
  context: otherAreaDocs,
  titles: { spec: "Billing specification" },
});
const found = search(currentDocs, [archiveBytes], "seat");
```

See the [CLI reference](../crates/skopos/README.md#compact) and the
[OpenSkopos 0.3 specification](../spec/0.3/README.md) for full details.
