---
name: openskopos
description: Record a team's decisions in the OpenSkopos format (.skopos.json, .skopos.yaml, INTENT.md, SPEC.md, GLOSSARY.md, CRITIQUE.md) and use the skopos command line tool to read, search, edit, check, version, compare, merge, compact and export them. Use when you write down or update goals, requirements, constraints, assumptions, risks, open questions, decisions, terms or critiques, when you read a plan kept in OpenSkopos, or when you hand decisions to OpenSpec, Kiro or Spec Kit.
license: Apache-2.0
---

# OpenSkopos

OpenSkopos captures a team's decisions as typed items with stable IDs (`FR3`,
`D12`, `Q1`) that people, commits and agents cite, while `skopos` checks
consistency and traceability. Full spec: https://openskopos.org/spec/0.3.md
(format 0.3).

## Rules

- `accepted` means in force. `proposed` means suggested but not agreed.
  `rejected` means decided against. Build only on accepted items.
- Record what the people who decide have decided. Do not add your own ideas as
  `accepted` unless you have authority to decide (you are the planner, or the
  user told you to decide); then record them as `accepted` with a rationale.
  If someone else must agree, use `proposed`. Do not leave decided work as
  `proposed`: readers will not act on it.
- Never invent an item ID or artifact ID. Let `skopos` assign IDs.
- An ID belongs to one item forever. When an item's meaning changes, replace
  it with `skopos supersede`: the new item gets a `supersedes` ref and the old
  item leaves the current version (earlier versions keep it).
- Keep rejected items; never act on them.
- Do not write email addresses, account IDs or other personal identifiers.
  Participants have only `id` (`P1`), `name` and `kind` (`human` or `ai`).
- A `final` version never changes. Changing a final file (`spec-v1.skopos.json`)
  automatically writes the next version (`spec-v2.skopos.json`) as a draft if
  it does not exist yet (otherwise pass `-o`).
- Run `skopos check` after every edit and fix every problem before you stop.
- Read and change data files with `skopos show`, `list`, `render`, `search`,
  `add`, `edit` and `supersede`. Do not open JSON or YAML with other tools or
  scripts.

## Check the tool

Run `skopos --version`. If missing, read `references/install.md` (or
`references/integrations.md` for the remote MCP server and browser tools).

## Read and change items

All commands work on JSON, YAML and Markdown files (`intent`, `spec`,
`glossary`, `critique`, `agent_rules`). Commands that modify a file check the
whole document first and write only if valid.

```bash
skopos render spec.skopos.json                     # whole document as text
skopos search refund decisions/                    # search files, folders and archives
skopos list spec.skopos.json --open                # open questions and critiques
skopos list spec.skopos.json --type decision --status accepted
skopos show spec.skopos.json Q1 FR2                # fields and links to/from
skopos add spec.skopos.json --type decision --text "Downgrade at year end." \
  --status accepted --ref resolves:Q1 --set rationale="No refunds."   # prints new ID
skopos edit spec.skopos.json Q1 --set answer="Downgrade at year end."
skopos supersede spec.skopos.json D1 --text "Refund the difference monthly."
```

- `skopos search <query> decisions/` searches current documents and
  `.skopos.jsonl.zst` archives together in one call. Hits are tagged `[current]`
  or `[archive]` with their latest status (`accepted`, `proposed`, `rejected`)
  and show when a newer item superseded or removed them. Use it whenever old
  code, old docs or a teammate mentions something missing from the current spec.
- `--set FIELD=VALUE` sets any field. Values starting with `[`, `{` or `"`, or
  `true`/`false`/`null`, are parsed as JSON; quote text that starts with those
  as JSON (`--set 'detail="[draft] ..."'`). `FIELD=` clears the field.
- `edit` never changes `id` or `type`; use `supersede` when meaning changes.
- To answer an open question, add a `decision` with `--ref resolves:Q1` and
  set the question's `answer`. Same for a critique with `resolution`.
- Add `--json` to `search`, `show` and `list` for JSON output.
- Editing a Markdown file rewrites it in canonical layout; if that would drop
  unstructured text, `skopos` stops and names the lines (move text into an
  item or ask before using `--force`).
- Common item types: `goal` (`G`), `success_signal` (`S`), `requirement`
  (`FR`), `story` (`ST`), `constraint` (`C`, requires `modality`: `always`,
  `never`, `prefer`, `avoid`, `ask_first`), `assumption` (`A`), `non_goal`
  (`N`), `risk` (`R`), `open_question` (`Q`), `decision` (`D`), `term` (`T`,
  requires `definition`), `critique` (`CR`). `owner`, `decided_by` and
  `proposed_by` take participant IDs (`P1`).

## Check and fix

```bash
skopos check spec.skopos.json SPEC.md     # exit 1 while problems remain (--json for patches)
skopos check --fix spec.skopos.json       # applies mechanical fixes (JSON/YAML only)
skopos fmt spec.skopos.json               # canonical key order (--check to report only)
skopos ids spec.skopos.json               # assign IDs to items added without IDs
```

## Reference guides (read only when needed)

- `references/install.md`: installing `skopos` (Homebrew, installers, Cargo, npm, release archives).
- `references/authoring.md`: file kinds, full item-type, field, ref and evidence tables, writing a new document from Markdown.
- `references/versions-and-merge.md`: finalizing versions, Markdown import workflow, `diff`/`history`/`trace`, merging parallel drafts, resolving conflicts, `compact`.
- `references/integrations.md`: exporting to OpenSpec/Kiro/Spec Kit, `--input` glossary bundling, remote MCP server, browser tools.
