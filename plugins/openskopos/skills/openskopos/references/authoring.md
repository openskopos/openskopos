# Authoring OpenSkopos documents

## Files

| Kind | Content | Data file | Markdown file |
|---|---|---|---|
| `intent` | Why the work exists and how the team knows it is done | `intent.skopos.json` or `.yaml` | `INTENT.md` |
| `spec` | The behavior that the work must have | `spec.skopos.json` or `.yaml` | `SPEC.md` |
| `glossary` | Terms with agreed meanings | `glossary.skopos.json` or `.yaml` | `GLOSSARY.md` |
| `critique` | Problems found in an input | `critique.skopos.json` or `.yaml` | `CRITIQUE.md` |
| `agent_rules` | Rules for agents in a project | `agent_rules.skopos.json` or `.yaml` | A section of `AGENTS.md` |

JSON is the canonical format. YAML has the same data. Markdown has every field
too, and is easiest for people to read and edit. With two artifacts of one kind
in a folder, add a name: `billing.spec.skopos.yaml`. In YAML, put dates and
times in quotes.

A data file has the artifact fields (`$schema`, `id`, `version`, `kind`,
`title`, `status`, `created_at`, `parents`, `id_counters`) and an `items`
array.

## Item types and fields

Every item has `id`, `type`, `text` (one plain statement), `status`
(`proposed`, `accepted` or `rejected`), and can have `detail` (Markdown),
`refs`, `evidence`, `proposed_by` (a participant ID) and `x-` keys. A field of
one type is not allowed on another type.

| Prefix | `type` | Use it for | Its own fields |
|---|---|---|---|
| `G` | `goal` | Why the work exists | `for` |
| `S` | `success_signal` | How the team knows a goal is met | `verification` |
| `FR` | `requirement` | A behavior the system must have, or an invariant | `priority` (`must`, `should`, `could`), `examples` |
| `ST` | `story` | A requirement from the view of a user | `acceptance_criteria`, `examples` |
| `C` | `constraint` | A rule about how to do the work | `modality` (required), `rationale`, `scope`, `enforced_by`, `approver`, `bring` |
| `A` | `assumption` | Taken as true without a check | `confirmation` (`unconfirmed`, `confirmed`, `refuted`), `owner`, `confirm_by` (a date) |
| `N` | `non_goal` | What the work will not do | `reason`, `deferred` (true or false) |
| `R` | `risk` | A problem that can occur | `likelihood`, `impact` (`low`, `medium`, `high`), `mitigation`, `owner` |
| `Q` | `open_question` | A question without an answer yet | `owner`, `blocking`, `options`, `answer` |
| `D` | `decision` | A choice that the team made | `rationale`, `alternatives`, `consequences`, `decided_by` |
| `T` | `term` | A word with an agreed meaning (the word is the `text`) | `definition` (required), `aliases`, `code_names` |
| `CR` | `critique` | A problem found in an input or released work | `severity` and `category` and `evidence` (required), `suggestion`, `target`, `resolution` |

- `modality` is `always`, `never`, `prefer`, `avoid` or `ask_first`. Only an
  `ask_first` constraint has `approver` (required for it: a role or a
  participant ID) and `bring` (what to show the approver).
- `severity` is `blocker`, `major`, `minor` or `note`. `category` is
  `ambiguity`, `gap`, `conflict`, `untestable`, `incorrect`,
  `unstated_assumption`, `scope_creep`, `over_specified` or `other`.
- `owner`, `decided_by` and `proposed_by` are participant IDs, such as `P2`.
- An example has `text` and an optional `kind`: `normal`, `edge` or
  `forbidden`.

A ref links to another item: `item`, an optional `rel`, and `artifact` and
`version` for an item in another artifact. The values of `rel` are `refines`,
`derived_from`, `depends_on`, `threatens`, `mitigates`, `resolves`,
`verifies`, `supersedes`, `contradicts` and `relates_to`. For example, `S1`
`verifies` `G1`, `ST1` `refines` `FR1`, `R1` `threatens` `FR1`, and `D1`
`resolves` `Q1`.

Evidence entries have a `kind`: `quote` (`text`, optional `from`,
`location`), `code` (`path`, `line_start`, optional `repo`, `line_end`,
`commit`, `snippet`), `discussion` (`text`, optional `speaker`) or `link`
(`uri`, optional `title`). Remove secrets from a `snippet`.

Outside the document, cite an item with a reference string:
`<artifact id>@<version>#<item id>`, such as `pa_7Hk2mQ9xR4tV8wZ1@2#FR3`.

## Write a new document

Start in Markdown with no front matter and no IDs. The reader adds the
artifact ID, the version, the status, `created_at` and the item IDs.

```markdown
# Self-serve plan downgrades

Customers want to pay less without talking to support.

## Goals

- Customers can lower their bill without waiting for support.
  - for: Org admins on monthly plans

## Success signals

- Support gets fewer downgrade tickets.
  - verification: Count downgrade tickets per month in the help desk.
  - verifies: G1

## Constraints

- Ask before adding a database migration.
  - modality: ask_first
  - approver: Tech lead
  - bring: The migration

## Open questions

- What happens to seats above the new limit?
  - status: proposed
  - blocking: true
  - option: Block the change
  - option: Remove the newest seats
```

- The H2 sections, in this order: Goals, Success signals, Requirements,
  Stories, Constraints, Assumptions, Non-goals, Risks, Open questions,
  Decisions, Terms, Critiques.
- An item with no status line is accepted. Write `- status: proposed` only on
  items that still need agreement.
- A list field has one line per value with a singular key: `ac`, `scope`,
  `bring`, `option`, `alternative`, `consequence`, `alias`, `code_name`.
  Examples use `example`, `normal`, `edge` or `forbidden` as the key.
- A ref is `- <rel>: <item>`, such as `- refines: FR1`. Refs to items in the
  same file use the IDs that the reader will assign: the first goal is `G1`,
  and so on in file order. Check them in the result.
- Evidence goes under `- evidence:`, one nested entry per piece, such as
  `- quote: ...`, `- code: lib/billing/retry.ex:41-48`, `- discussion: ...` or
  `- link: https://...`.
- Detail paragraphs go after a blank line, indented by two spaces.

The kind comes from the file name (`INTENT.md` is `intent`). Check the file,
then make the data file:

```bash
skopos check INTENT.md
skopos convert --to yaml INTENT.md -o intent.skopos.yaml
skopos check intent.skopos.yaml
```

A team can keep only the Markdown file. Keep the data file when other tools
read it, or when the work will have more versions.
