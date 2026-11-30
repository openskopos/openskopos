# 6. Working in parallel

OpenSkopos artifacts have a straight line of versions: version 1, version 2,
version 3. There are no branches inside one artifact. When two people or two
agent runs work on the same area at the same time, they produce two separate
documents and combine them with `skopos merge`.

## Two teams edit from the same version

Priya and Hannah (staff engineer on the platform team) both start from version
1 of the seat-limits spec (`v1.skopos.json`).

- Priya creates version 2 (`priya-v2.skopos.json`), tightening `FR1` to block
  downgrades immediately and adding `FR3` for audit logging.
- Hannah creates a new artifact (`hannah-seats.skopos.json`) from version 1,
  rewording `FR1` to allow a 48-hour grace period and adding `C1` for database
  locking.

## Merge with a common base

Priya picks her document as main and merges Hannah's document in, passing
`v1.skopos.json` as `--base`:

```bash
skopos merge priya-v2.skopos.json hannah-seats.skopos.json \
  --base v1.skopos.json \
  -o merged.skopos.json
```

```text
pa_5Qk9Ts3Hv7Mw2Zd8@2 + pa_8Rc2Nx6Jb4Pf1Lu5@1 -> pa_5Qk9Ts3Hv7Mw2Zd8@3 (draft)
new        FR4  from FR1 of the other document
new        C1   from C1 of the other document
1 conflict:
  FR1 or FR4: text
```

Look at how `skopos merge` handles each case:

- Non-overlapping changes merge cleanly. Priya's `FR3` stays, and Hannah's `C1`
  is copied in with a `derived_from` ref pointing back to Hannah's artifact.
- New items from the other document get fresh IDs from main's `id_counters`,
  and any internal `refs` pointing to them are rewritten automatically.
- Conflicts never inject `<<<<<<<` markers into the file. Instead, both versions
  of `FR1` stay in the draft as `proposed` items (`FR1` and `FR4`), with `FR4`
  carrying a `contradicts` ref to `FR1`. The merged document is always valid
  JSON or YAML.

If two drafts have no shared base (for example, two independent agent runs),
omit `--base`. `skopos merge` pairs items of the same type with similar text
and prints each pair so you can confirm or override pairings with
`--pair MAIN_ID=OTHER_ID`.

## List and resolve conflicts

In CI or before finalizing a draft, Priya checks for open conflicts:

```bash
skopos conflicts merged.skopos.json
```

```text
FR1 or FR4: text
```

`skopos conflicts` exits with code 1 while any conflict remains open.

Priya, Mateo, and Hannah talk through the grace period and agree to go with
Hannah's 48-hour window (`FR4`). Priya resolves the conflict with one command:

```bash
skopos resolve merged.skopos.json FR4
```

`skopos resolve` sets `FR4` to `accepted` and `FR1` to `rejected`. The rejected
option stays in the record so future readers can see both choices that were
considered.

## Share terms in a glossary

As multiple specs grow across the billing and platform areas, Hannah and Mateo
keep shared vocabulary (`Seat`, `Plan`, `Billing period`) in one `glossary`
artifact (`glossary.skopos.json`). They list that glossary in each spec's
`parents` field with `rel: input`. When a term is defined in one place, agents
and teammates stop using the same word for two different concepts.

After months of versions, merges, and scattered terms, the billing folder starts
getting crowded. In the next chapter, Priya uses compaction to fold it back
into a clean current state.
