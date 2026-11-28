# Compaction

Over the life of a project, decision records grow fast. A spec picks up
versions, rejected ideas stay in the file, questions get answered, and
assumptions get refuted. Two teams or two agent runs can also produce separate
specs for the same area of the product.

After a few months, reading the folder becomes hard. A new coworker or an AI
agent opening the repository has to trace across versions and parallel files
just to learn what the team currently agrees on. Deleting old files would solve
the clutter, but you would lose the reason behind past choices and break old
references in commits, tickets, and code.

Compaction solves this tension. It folds the documents of one area into one
clean current draft per kind, plus one glossary draft for terms. Your team
reviews those drafts, resolves any conflicts, and continues working from the
clean result. Meanwhile, the old versions stay untouched in the archive, every
past decision stays searchable, and every old reference string still traces
forward to where the item lives now.

Compaction is a prototype for format 0.3. It only writes drafts and never
deletes or moves your existing files.

## When to compact (and when to skip it)

Run compaction when an area has enough history that the current rules are hard
to read at a glance:

- A spec has accumulated many rejected decisions, answered questions, resolved
  critiques, or refuted assumptions.
- Parallel work has left two or more documents of the same kind in one area.
- Terms are scattered across several specs and should live together in one
  glossary.

Skip compaction while work is still in flight:

- An artifact in the area still has an open `draft` version. Compaction stops
  until every artifact's latest version is `final`.
- Your documents are small and clear, with one file per kind and little old
  history. Compaction skips unchanged kinds automatically, so there is nothing
  to gain yet.

## The simplest case: cleaning up one artifact

Start with the most common case. One area has a single spec that has gone
through three versions. Version 3 still carries a rejected decision (`D1`), an
answered question (`Q1`), and a term (`T1`) alongside the current requirements
and open questions.

Running `skopos compact` writes version 4 of the same spec as a draft:

![Version 3 of a spec becomes version 4 of the same artifact, with only the current items and the same item IDs.](images/compaction-continue.svg)

Look at what stays stable in this case:

- The artifact keeps its ID, and every kept item keeps its ID (`FR2`, `FR3`,
  `Q2`). Reference strings in commits, tickets, and code (`pa_4Hs8…#FR3`) keep
  working with no edits.
- `id_counters` is raised to the highest number seen across all versions, so
  removed IDs are never reused.
- Version 4 records both `previous_version` and `replaces` pointing to version
  3. That `replaces` parent tells `skopos history` that version 4 is a
  compaction. Rejected items keep their `rejected` state in history, answered
  questions and other finished items keep their last state (`in_force` or
  `proposed`), and terms moved into the glossary become `carried`. None of them
  look like accidental deletions (`dropped`).

If a single artifact loses no items, receives no terms, and has no changes, no
draft is written and it is listed under `unchanged`.

## Folding several documents of the same kind

When parallel sessions or separate teams have left two or more artifacts of the
same kind in one area, compaction folds their current items into a new version 1
draft:

![Two specs fold into a new artifact. Each item gets a new ID and a derived_from ref, and refs between items are rewritten.](images/compaction-fold.svg)

Because items from several artifacts are combined, compaction handles the
cross-document plumbing for you:

- Parents: Each folded artifact becomes a `replaces` parent on the new draft.
  `skopos history` treats the old artifacts as retired and marks their carried
  items as `carried`.
- Provenance: Every carried item gets a new ID and a `derived_from` ref pointing
  to its original artifact, version, and item ID.
- Rewritten refs: Refs between carried items are updated to the new artifact and
  new IDs (`FR1` now refines `D2`). Refs into unchanged artifacts or outside the
  area stay intact. `supersedes` refs keep pointing at the original superseded
  item. Other refs to left-out items are removed.
- Participants: Participant tables (`P1`, `P2`, ...) are merged by name and
  kind. Participant IDs in `proposed_by`, `decided_by`, `owner`, `approver`,
  `resolution.decided_by`, and `evidence[].speaker` are remapped so people are
  never mixed up across artifacts.
- Critique targets: Open critiques whose `target` names a carried item have
  their `target` rewritten to the new artifact and item ID.

## A full area before and after compaction

Put those two behaviors together across an entire area. In the example below,
one area has two specs, an existing glossary, and an intent:

![Before compaction, an area has two specs, a glossary and an intent. After, it has a new spec draft, a glossary draft, and the intent unchanged.](images/compaction-overview.svg)

After compaction:

- The two specs fold into one new spec draft, leaving out the rejected,
  superseded, and answered items.
- The existing glossary continues as version 3, keeping its IDs while pulling in
  the terms from both specs.
- The intent has no items to remove and no terms to move, so it stays unchanged
  with no draft.
- Every old reference string (such as `pa_7Wn3Kd5Pz1Gy8Fb2#D1`) still resolves
  when you run `skopos history` or `skopos trace` across the old and new files.

## What stays and what gets left out

Compaction evaluates the latest final version of each artifact in the area (and
reads earlier versions you pass so history can check the full chain). Each item
is handled by these rules:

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

If any artifact's latest version is still a `draft`, compaction returns an error
and writes nothing.

## How terms and conflicts work

Compaction moves every current `term` item from every kind into the glossary
draft. Existing glossary items always come first so the glossary keeps its own
item IDs.

- Exact duplicates collapse cleanly. When two artifacts define `"Seat"` with the
  same definition (ignoring letter case and outer spaces), one term stays in the
  glossary. If one copy is `accepted` and the other is `proposed`, the merged
  term is `accepted`. Their `aliases`, `code_names`, and `evidence` lists are
  combined, and the kept term carries `derived_from` refs to every source so all
  old references stay traceable.
- Conflicting definitions stay for review. When two artifacts define `"Plan"`
  differently (or give different `detail` text), both stay in the glossary draft
  as `proposed`, with a `contradicts` ref between them:

![In the glossary draft, two Plan terms stay as a proposed pair with a contradicts ref, and two identical Seat terms merge into one.](images/compaction-terms.svg)

Resolve term conflicts with the same commands you use after `skopos merge`:

```bash
skopos conflicts compacted/glossary.skopos.json
skopos resolve compacted/glossary.skopos.json T4
```

## Repeated compaction and traceability

An area can be compacted again months later. History follows `replaces` parents
and `derived_from` chains across every generation:

![A compacts into C, D later supersedes an item of C, and C and D compact into E. Tracing the old item of A shows where it is now.](images/compaction-repeated.svg)

When you run `skopos history` or `skopos trace A#D1` over all five documents:

- `A#D1` and `C#D1` both report `superseded` by `D@1#D1` and `E@1#D3`.
- Items that were never superseded (such as `A#D2` carried to `C#D2` and then
  `E#D1`) show `carried` on `A` and `C`, and `in force` on `E`.
- Each compacted item links only to its immediate predecessor (`E` links to `C`,
  `C` links to `A`), so `derived_from` lists stay short even after many rounds
  of compaction.

## Cross-area supersession with `--context`

A decision in one area can supersede a decision in another area. If you compact
only the first area's files, compaction has no way to see the superseding item
in the second area.

Pass the other areas' latest files with `--context` so compaction reads their
`supersedes` links without compacting those files:

```bash
skopos compact billing/*.skopos.json \
  --context onboarding/spec.skopos.json \
  --out compacted
```

## Searching current documents and archives

When older versions are stored in compressed `.skopos.jsonl.zst` archives (JSON
Lines compressed with Zstandard), search streams both current documents and
archives together.

- Each matching item appears once with its newest known version and status.
- Each hit is labeled with `source` (`current` or `archive`), with current hits
  sorted first.
- If a query matched only an earlier version before the item was rewritten,
  rejected, or removed, the hit reports `matched_version`, `matched_source`,
  `matched_in_latest: false`, and `removed_in_version` when removed.
- Archives support concatenated Zstandard frames and enforce an 8 MiB window
  limit so browser and WebAssembly readers stay fast with low memory use.

## Using compaction from CLI, Rust, and JavaScript

### CLI

```bash
# Preview the compaction report without writing files
skopos compact billing/*.skopos.json

# Write <kind>.skopos.json drafts into a folder
skopos compact billing/*.skopos.json --out compacted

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
[draft 0.3 specification](../spec/0.3/README.md) for full details.
