# Versions, merging and compaction

## Versions

A version is `draft` or `final`. Changing a draft keeps its version number.
`skopos merge` and a change to a final version make the next version for you.
To finalize a draft, set `status: final` and add `finalized_at` (an RFC 3339
time, such as `"2026-11-25T16:00:00Z"`), then run `skopos check`. Finalize
only when the people who decide say so, and not while a merge conflict is
open.

Name the files of each version `<name>-v<N>`, such as `intent-v1.skopos.yaml`,
and keep every earlier version file, so that `trace`, `history` and `diff` can
show what changed and what replaced a removed item.
To change a final version, use `skopos add`, `edit` or `supersede` on it, or
edit its Markdown and import it:

```bash
skopos convert --to md intent-v1.skopos.yaml -o INTENT.md
# edit INTENT.md: new items without IDs, or "- new: <text>"
skopos import INTENT.md --stored intent-v1.skopos.yaml -o intent-v2.skopos.yaml
```

If the content changed, the result is version n+1 as a draft, with a
`previous_version` parent. If the stored version is a draft, the file replaces
it and keeps its number. To make the next version by hand: copy the file, add
1 to `version`, set `status: draft`, remove `finalized_at`, `method` and
`session`, set a new `created_at`, and make the first parent
`{rel: previous_version, artifact: <same id>, version: <n>}`. Keep every ID and
`id_counters`.

Read what changed and what is in force now:

```bash
skopos diff intent-v1.skopos.yaml intent-v2.skopos.yaml
skopos history intent*.skopos.yaml
skopos trace Q1 intent*.skopos.yaml
```

`trace` and `history` need the earlier version files: given only the current
file, a removed item is not found. When two files have the same version
number, the first file given is used, so list the current file first.

## Merge several documents into one

Use merge for two drafts of the same work, such as two sessions or two agent
runs from the same input. Pick one document as main. The result is the next
version of main, as a draft, with the other document as an `input` parent.

```bash
skopos merge main.skopos.json other.skopos.json --base v1.skopos.json -o merged.skopos.json
```

- With `--base` (the common earlier version), items pair by ID, and a change
  that only one side made merges by itself.
- Without `--base`, items of the same type with similar text pair. Read each
  `paired` line of the summary. If a pair is wrong, merge again with
  `--pair MAIN_ID=OTHER_ID` for each right pair. Then no other items pair.
- A new item from the other document gets a new ID from main's counters and a
  `derived_from` ref to where it came from.
- For three or more documents, merge them one at a time into the result:

```bash
skopos merge a.skopos.json b.skopos.json -o merged.skopos.json
skopos merge merged.skopos.json c.skopos.json -o merged.skopos.json
```

A conflict keeps both items as `proposed`, with a `contradicts` ref from the
other item to main's item, so the file is always valid. List the open
conflicts (exit code 1 while one is open):

```bash
skopos conflicts merged.skopos.json
```

Resolve every conflict. If you have the authority to decide, choose the item
that matches the latest decisions, and record why in a decision item.
Otherwise show each conflict to the person who decides, and let them choose.
Then accept the choice; the other item becomes `rejected` and stays in the
record:

```bash
skopos resolve merged.skopos.json FR3
skopos check merged.skopos.json
```

## Compact a long history

When an area has many versions, compact them into one draft that holds only
what is in force or proposed. Give every version of each artifact. The old
versions go into a compressed archive that `skopos search` still reads. The
command stops if the latest version of an artifact is a draft, and it does not
move or delete files.

```bash
skopos compact intent-v*.skopos.yaml --out compacted
```
