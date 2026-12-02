# 3. Editing in Markdown

Priya is happy working in YAML or JSON, but Mateo prefers writing and reviewing
specs in plain Markdown. OpenSkopos defines a Markdown format for this. A team
can store JSON or YAML in the repository and edit in Markdown, because a
conversion in either direction keeps every field.

## Convert a stored document to Markdown

Priya converts version 1 of the intent document to `INTENT.md` and hands it to
Mateo:

```bash
skopos convert --to md intent.skopos.yaml -o INTENT.md
```

The Markdown file puts envelope fields in YAML front matter and groups items
under readable headings:

```markdown
---
schema: https://openskopos.org/schema/artifact/0.3.json
id: pa_4Hs8Lm2Qx6Vr9Tc3
version: 1
kind: intent
status: draft
participants:
  - id: P1
    name: Mateo
    kind: human
  - id: P2
    name: Priya
    kind: human
decider: P1
id_counters:
  G: 1
  FR: 1
  C: 1
  Q: 1
created_at: '2026-11-11T09:00:00Z'
---

# Self-serve plan downgrades

## Goals

- G1: No user loses access by surprise when an org moves to a smaller plan.
  - for: Members of orgs that downgrade

## Requirements

- FR1: A plan change that leaves too many seats active shows a warning.
  - status: proposed
  - priority: must

## Constraints

- C1: Ask before changing billing database tables.
  - modality: ask_first
  - approver: P2

## Open questions

- Q1: Do guest accounts count toward the seat limit?
  - status: proposed
  - owner: P1
```

Notice that `status: accepted` is omitted on `G1` and `C1` because `accepted`
is the default in Markdown. Every field survives a round trip back to JSON or
YAML.

## Edit with generous reading rules

Mateo opens `INTENT.md` in his editor. He accepts `FR1` and adds the seat count
to its text. He rejects `Q1`, because the team has decided that guests never
count as seats. He also adds a new requirement, and leaves out its ID:

```markdown
## Requirements

- FR1: A plan change that leaves too many seats active shows a warning with the count.
  - priority: must
- Admins get an email after each plan change.
  - priority: could

## Open questions

- Q1: Do guest accounts count toward the seat limit?
  - status: rejected
  - owner: P1
```

The Markdown reader is designed for hand edits:

- An item without an ID gets the next ID from `id_counters` automatically.
- A new file can start with no front matter. The reader then takes the kind
  from the file name (`INTENT.md` has the kind `intent`), makes a new artifact
  ID, and fills in `created_at`.
- Small typos like `Priority: Must` or a duplicate ID are normalized with a
  warning to standard error instead of aborting on the first mistake.

Mateo can check his Markdown edits directly at any time:

```bash
skopos check INTENT.md
```

## Change one item from the command line

Priya wants to add a question, but she does not want to edit Mateo's file by
hand. She adds it from the command line instead:

```bash
skopos add INTENT.md --type open_question \
  --text "Does a downgrade start at once or at the end of the billing period?" \
  --set owner=P2
```

The command prints the new ID, `Q2`. `skopos edit` changes the fields of an
item, and `skopos supersede` replaces an item with a new one. AI coding agents
use the same commands, so they never edit the file by hand.

These commands write the whole file again, in the layout that `skopos` uses.
Text outside the items, such as a note that Mateo writes under a heading, has
no place in that layout. If a command would lose text like that, it changes
nothing and names the line:

```text
INTENT.md: line 32: text that is not in an item is ignored
INTENT.md: line 32: text on this line is not written again
INTENT.md: not changed, because writing it again would lose the text above. Move notes into items, or give --force to write it anyway.
```

Mateo can move the note into an item, for example into the `detail` of
`FR1`. If the note is not needed, Priya can run the command again with
`--force`, and the note is removed.

## Save the next version with `import`

Later, the team finalizes version 1: it gets `status: final` and a
`finalized_at` time. A final version never changes. Priya keeps it in its own
file, `intent-v1.skopos.yaml`, so that each version has a file.

Mateo goes on editing `INTENT.md`. To save his edits, Priya runs
`skopos import`. It compares the Markdown file with the stored final version
and makes version 2, as a draft:

```bash
skopos import INTENT.md --stored intent-v1.skopos.yaml -o intent-v2.skopos.yaml
```

```text
INTENT.md: new draft version 2
```

`skopos import` follows three rules:

- If the stored file is `final` and the content changed, `skopos import` creates
  the next version (`version + 1`) as a `draft`, and adds a `previous_version`
  entry in `parents` pointing to the stored version.
- If the stored file is `final` and nothing changed, it writes the stored
  version unchanged.
- If the stored file is still a `draft`, it updates that draft in place and
  keeps the same version number.

## Include glossary terms and rules for readers

When Priya exports a spec to Markdown for a review or for an AI coding agent,
she can copy accepted terms from the team's glossary and accepted rules from
`agent_rules` into the bottom of the Markdown file using `--input`:

```bash
skopos convert --to md spec.skopos.json \
  --input glossary.skopos.json \
  --input agent_rules.skopos.json \
  -o SPEC.md
```

Readers see all relevant definitions in one file, and `skopos import` ignores
those copied sections when reading edits back in.

Next, Priya and Mateo connect items to each other with `refs` and learn how
decisions evolve over time.
