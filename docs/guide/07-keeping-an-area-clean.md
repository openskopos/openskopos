# 7. Keeping an area clean

Six months after launch, the billing folder holds dozens of version files, two
specs from separate workstreams, rejected decisions, answered questions, and
terms defined inside individual specs. Devon opens the folder and has to piece
together which rules currently apply. Coding agents hit the same problem when
they load that folder into a session.

## Why local compaction beats harness compaction

If you want coding harnesses to make good choices, they need consistent and
reliable access to your team's decisions with full traceability. Loading dozens
of old versions into every session fills the context window quickly. When that
happens, the coding harness runs its own context compaction to summarize the
thread and keep going.

Relying on harness compaction to remember team decisions is risky. A harness
summarizes to reduce token cost and finish the current task, so nuances,
rejected options, who decided what, and exact replacement links can disappear
silently. That summary also disappears when the session ends.

Local `skopos` compaction gives your team a better setup:

- The current rules are always available in one clean set of files in the
  repository, so every person and every agent starts from the same accepted
  decisions.
- Full history stays intact and searchable in the archive whenever an engineer
  or an agent needs to check why an older decision changed.
- Compaction follows fixed rules and validates every output against the schema.
  Every carried item keeps an explicit link back to its source item, so nothing
  depends on a lossy summary.

`skopos compact` writes drafts into an output folder and never moves or deletes
your existing files, so your team can review the result before finalizing.

## Compact one area

Priya runs `skopos compact` on the billing files:

```bash
skopos compact billing/*.skopos.json --out compacted
```

```text
glossary: next version pa_9Lp4Wd7Ks2Hq6Nb3@3 (draft), 3 items, from pa_9Lp4Wd7Ks2Hq6Nb3@2
spec: new artifact pa_5Cb8Nw2Rt6Lk9Qm3@1 (draft), 3 items, from pa_4Hs8Lm2Qx6Vr9Tc3@3, pa_7Wn3Kd5Pz1Gy8Fb2@1
unchanged: intent pa_2Xc5Rv8Tn1Mb4Kz7@4
left out: 4 (answered 1, duplicate 1, rejected 1, superseded 1)
term conflict: "plan" T4, T6: reject one before you finalize
```

![Before compaction, an area has two specs, a glossary and an intent. After, it has a new spec draft, a glossary draft, and the intent unchanged.](../images/compaction-overview.svg)

Here is what `skopos compact` did for the team:

- Kept every accepted (`in_force`) and `proposed` item, including any item
  whose replacement is still `proposed`.
- Left out rejected items, items superseded by an accepted item, accepted open
  questions with a non-empty answer, critiques with a non-open resolution, and
  refuted assumptions.
- Continued the single existing glossary as version 3 (keeping its item IDs)
  and folded the two specs into one new spec draft. In the new draft, links
  between carried items, participant IDs, and open critique targets are updated
  to match the new IDs.
- Merged duplicate `"Seat"` terms into one accepted term with `derived_from`
  refs pointing to both sources, and kept conflicting `"Plan"` definitions as a
  `proposed` pair so Mateo can resolve them with `skopos resolve`.
- Skipped the unchanged `intent` artifact instead of writing an empty update.

## How history stays accurate after compaction

In the `parents` list of each compacted draft, `skopos compact` adds an entry
with `rel: replaces` pointing to each older artifact version that the draft
replaces. When a single artifact continues as its next version, that `replaces`
entry points to the artifact's own previous version.

When Devon or a coding agent runs `skopos history` or `skopos trace` across the
old and new files, `skopos` reads those `replaces` links and gives the right
status for every older item:

- Items removed from a continuing artifact keep their last state (`rejected`,
  `in_force`, or `proposed`) instead of appearing as accidental drops.
- Items carried into a new artifact or moved into the glossary show as
  `carried` and point forward to their new location.
- Even after several rounds of compaction, if a later decision supersedes a
  carried item, the original item before compaction also shows as `superseded`.

## Catch cross-area supersessions with `--context`

If a decision in the `onboarding` area superseded a decision in `billing`,
Priya passes the other area's latest files with `--context`. Compaction reads
those `supersedes` links without compacting `onboarding`:

```bash
skopos compact billing/*.skopos.json \
  --context onboarding/spec.skopos.json \
  --out compacted
```

## Search current files and compressed archives

With `--out compacted`, `skopos compact` writes each draft alongside
`compacted/archive.skopos.jsonl.zst`, a Zstandard-compressed JSON Lines archive
of all compacted input versions (or pass `--archive PATH` to pick a custom
archive path).

Devon and coding agents can search current documents and compressed archives
together in one command:

```bash
skopos search "warning banner" billing/spec.skopos.json billing/archive.skopos.jsonl.zst
```

```text
[current] pa_5Cb8Nw2Rt6Lk9Qm3@1#FR3 (accepted)  A plan change that leaves too many seats is blocked.
[archive] pa_4Hs8Lm2Qx6Vr9Tc3@2#FR1 (accepted, superseded by pa_5Cb8Nw2Rt6Lk9Qm3@1#FR3) [matched in v2, removed in v3]  A plan change that leaves too many seats shows a warning.
```

Each hit shows whether its newest known version lives in `[current]` or
`[archive]`, and flags hits that matched only an older version before the item
changed or was removed. Each hit also shows its state from the history of
all the files you pass, as `skopos history` gives it. The old `FR1` is still
`accepted` in its own artifact, but `FR3` in the new spec supersedes it, so
search says so. Pass `--json` for structured output. The same streaming
search is available in `skopos-core` and `@openskopos/core`.

Read [Compaction](../compaction.md) for the full set of diagrams, rules, and
edge cases.

In the next chapter, Priya renders the compacted spec for review and hands it
off to coding agents.
