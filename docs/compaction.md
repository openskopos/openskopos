# Compaction

Teams accumulate versions and parallel documents over months of work. Old
decisions get rejected or replaced, open questions get answered, and two teams
can end up with two specs for the same area. Compaction folds all of those
files back into one clean current draft per kind, plus one glossary draft for
the terms, while keeping every older decision traceable.

Compaction is a prototype for format 0.3. It writes drafts and leaves your
existing files untouched so your team can review the result before finalizing.

## How compaction works at a glance

![Before compaction, an area has two specs, a glossary and an intent. After, it has a new spec draft, a glossary draft, and the intent unchanged.](images/compaction-overview.svg)

Every carried item keeps a link back to where it came from, and every old
reference string (such as `pa_7Wn3Kd5Pz1Gy8Fb2#D1`) still resolves when you run
`skopos history` or `skopos trace` across the old and new files.

## What stays and what gets left out

Compaction looks at the latest final version of each artifact in the area (plus
any earlier versions you pass so history can verify the full chain). Each item
falls into one of two buckets:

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
error. Finalize or discard open drafts before compacting.

## Two ways a draft is written

Compaction chooses between continuing an existing artifact and starting a new
one based on how many artifacts of that kind exist in the area.

### One artifact of a kind: continue with the same IDs

When an area has only one `spec` (even across 40 versions), the compacted draft
is simply the next version of that same artifact:

![Version 3 of a spec becomes version 4 of the same artifact, with only the current items and the same item IDs.](images/compaction-continue.svg)

Because the artifact ID and item IDs do not change, every reference string in
commits, tickets, and code (`pa_4Hs8…#FR3`) keeps working as-is.

The self-`replaces` parent tells `skopos history` that version 4 is a
compaction. Rejected items stay `rejected` in history, settled items keep their
state, and terms moved into the glossary become `carried` instead of looking
like someone accidentally deleted them (`dropped`).

If a single artifact loses no items, gets no terms, and has no changes, no
draft is written and it appears under `unchanged`.

### Several artifacts of a kind: fold into a new artifact

When parallel work left two or more artifacts of the same kind in one area,
compaction folds their current items into a new version 1 draft:

![Two specs fold into a new artifact. Each item gets a new ID and a derived_from ref, and refs between items are rewritten.](images/compaction-fold.svg)

What happens to links and metadata when items fold together:

- Parents: Each folded artifact becomes a `replaces` parent on the new
  draft. `skopos history` marks their carried items as `carried` and treats the
  old artifacts as retired.
- Rewritten refs: Refs between carried items point to the new artifact and
  new IDs (`FR1` now refines `D2`). Refs into unchanged artifacts or outside
  the area stay intact. `supersedes` refs keep pointing at the original
  superseded item. Other refs to left-out items are removed.
- Participants: Participant tables (`P1`, `P2`, ...) are merged by name and
  kind, and participant IDs in `proposed_by`, `decided_by`, `owner`, `approver`,
  `resolution.decided_by`, and `evidence[].speaker` are remapped so people are
  never mixed up across artifacts.
- Critique targets: Open critiques whose `target` names a carried item get
  their `target` rewritten to the new artifact and item ID.

## How terms and conflicts work

Compaction moves every current `term` item from every kind into the glossary
draft. Existing glossary items always come first so the glossary keeps its own
item IDs.

- Exact duplicates collapse cleanly. If two artifacts define `"Seat"` with
  the same definition (ignoring letter case and outer spaces), one term stays in
  the glossary. If one copy is `accepted` and the other is `proposed`, the
  merged term is `accepted`. Their `aliases`, `code_names`, and `evidence` lists
  are combined, and the kept term carries `derived_from` refs to both sources so
  both old references stay traceable.
- Conflicting definitions stay for review. If two artifacts define `"Plan"`
  differently (or give different `detail` text), both stay in the glossary draft
  as `proposed`, with a `contradicts` ref between them:

![In the glossary draft, two Plan terms stay as a proposed pair with a contradicts ref, and two identical Seat terms merge into one.](images/compaction-terms.svg)

You resolve term conflicts with the same commands used after `skopos merge`:

```bash
skopos conflicts compacted/glossary.skopos.json
skopos resolve compacted/glossary.skopos.json T4
```

## Repeated compaction and traceability

When an area is compacted more than once, history follows `replaces` parents
and `derived_from` chains across every generation:

![A compacts into C, D later supersedes an item of C, and C and D compact into E. Tracing the old item of A shows where it is now.](images/compaction-repeated.svg)

When you run `skopos history` or `skopos trace A#D1` over all five documents:

- `A#D1` and `C#D1` both show `superseded` by `D@1#D1` and `E@1#D3`.
- Items that were never superseded (such as `A#D2` carried to `C#D2` and then
  `E#D1`) show `carried` on `A` and `C`, and `in force` on `E`.
- Each compacted item links only to its immediate predecessor (`E` links to `C`,
  `C` links to `A`), so `derived_from` lists stay short after many compactions.

## Cross-area supersession with `--context`

Sometimes a decision in one area supersedes a decision in another area. If you
compact only the first area's files, compaction cannot see the superseding item
in the second area.

Pass the other areas' latest files with `--context` so compaction reads their
`supersedes` links without compacting them:

```bash
skopos compact billing/*.skopos.json \
  --context onboarding/spec.skopos.json \
  --out compacted
```

## Searching current documents and archives

After old versions move into compressed `.skopos.jsonl.zst` archives (JSON Lines
compressed with Zstandard), search reads both current documents and archives
together as a stream.

- Each matching item appears once with its latest known version and status.
- Each hit is labeled with `source` (`current` or `archive`), with current hits
  sorted first.
- If a query only matched an older version before the item was rewritten,
  rejected, or removed, the hit reports `matched_version`, `matched_source`,
  `matched_in_latest: false`, and `removed_in_version` when removed.
- Archives support concatenated Zstandard frames and enforce an 8 MiB window
  limit so browser and WebAssembly readers stay fast and use little memory.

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

### JavaScript / WebAssembly (`@openskopos/core`)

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
