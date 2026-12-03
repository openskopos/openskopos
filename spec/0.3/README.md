# OpenSkopos 0.3

Status: published. All 0.x versions are unstable, and each new 0.y version can
have breaking changes (see [Format versions](#12-format-versions)).

OpenSkopos is a file format and a set of tools for the decisions that a team
makes before work is handed over to an AI agent. The file format captures the
team's decisions as typed items, such as goals, requirements, constraints,
risks and critiques. Each item has a stable ID, for example `S1` or `CR3`,
that keeps its meaning in every version of the document so people and agents
can cite it in commits and tickets. The tools check documents for consistency
and trace how decisions change over time.

This specification is for people who write tools that read or write OpenSkopos
documents, and for people who want to know the exact meaning of every field in
an OpenSkopos document.

- JSON Schema: [`schema/artifact/0.3.json`](../../schema/artifact/0.3.json),
  served at `https://openskopos.org/schema/artifact/0.3.json` after the
  maintainers publish it
- Conformance cases: [`conformance/`](../../conformance/)
- Changes between versions: [CHANGELOG.md](../CHANGELOG.md)

## Contents

1. [Words in this specification](#1-words-in-this-specification)
2. [Files and formats](#2-files-and-formats)
3. [The document](#3-the-document)
4. [Items](#4-items)
5. [Links between items](#5-links-between-items)
6. [Item IDs and reference strings](#6-item-ids-and-reference-strings)
7. [ID counters](#7-id-counters)
8. [Versions and parents](#8-versions-and-parents)
9. [Rules that the schema cannot check](#9-rules-that-the-schema-cannot-check)
10. [Markdown](#10-markdown)
11. [Glossaries](#11-glossaries)
12. [Format versions](#12-format-versions)
13. [Conformance](#13-conformance)

## 1. Words in this specification

"Must" and "must not" state a requirement. "Can" states something that is
allowed but not required.

| Word | Meaning |
|---|---|
| Artifact | One subject or feature that a team documents over time, for example the intent for a feature. It has one artifact ID and one or more versions. |
| Version | One state of an artifact. Each version is a full document, not a list of changes. |
| Document | The data of one version, in JSON, YAML or Markdown. |
| Item | One typed statement in a document, for example a goal or a risk. |
| Kind | The type of a document, for example `intent` or `glossary`. |
| Method | The process that made a version, for example a facilitated workshop. |
| Tool | Software that reads or writes documents. |

The format version (0.3) and the version number of an artifact (1, 2, 3) are
different numbers. Version 3 of an artifact can use format 0.3.

## 2. Files and formats

There are three formats for a document:

| Format | Role | Contains every field |
|---|---|---|
| JSON | The canonical format. Tools store documents and make sure that they are valid in this format. | Yes |
| YAML | The same data as JSON. The same JSON Schema applies. | Yes |
| Markdown | The format for people who read and write documents by hand. See [section 10](#10-markdown). | Yes |

A tool writes JSON or YAML directly. An example of a tool is an AI agent that
helps a team write a document. The tool makes sure that the document is valid
against the schema. Markdown is for people. A reader of Markdown is generous
(10.5), because people write Markdown by hand. A tool does not need Markdown.

Files use UTF-8.

### 2.1 File names

The name of a data file is the kind of the document and the suffix
`.skopos.json` or `.skopos.yaml`, for example `intent.skopos.json`. Editors can
use this suffix to match the schema to a file.

The name of a Markdown file is the kind in capital letters, for example
`INTENT.md`,
`SPEC.md`, `GLOSSARY.md` or `CRITIQUE.md`.

The team chooses the folder. The Markdown file contains every field, so a
team can keep only the Markdown file, and let tools make the JSON when they
need it. If one folder contains two artifacts of the same kind, the team adds
a name before the kind, for example `billing.intent.skopos.json`.

### 2.2 YAML

A YAML document must use only the data types of JSON: maps, lists, strings,
numbers, booleans and null. Some YAML parsers read unquoted dates as dates and
`yes` or `no` as booleans. To prevent this, a writer must put these in quotes:

- Dates and times, for example `"2026-11-04T10:30:00Z"`.
- The keys `"yes"` and `"no"` of `ratification`.

## 3. The document

A document is a JSON object. These are its fields:

| Field | Required | Meaning |
|---|---|---|
| `$schema` | Yes | The URL of the format version, for example `https://openskopos.org/schema/artifact/0.3.json`. |
| `id` | Yes | The artifact ID: `pa_` and 16 to 32 letters and digits, for example `pa_7Hk2mQ9xR4tV8wZ1`. All versions of an artifact have the same ID. The ID is an opaque identifier with no embedded meaning. |
| `version` | Yes | The version of the artifact. An integer that starts at 1. |
| `kind` | Yes | The type of document. Lowercase letters, digits and `_`, that starts with a letter. The kind does not change between versions. |
| `title` | Yes | A short title, 1 to 200 characters. |
| `summary` | No | A short introduction in Markdown. |
| `status` | Yes | `draft` or `final`. A draft can change. A final version never changes. |
| `method` | No | The method that made this version, if a method made it: `id` (lowercase letters, digits and `-`) and an optional `version`. |
| `session` | No | The working session that made this version, if there was one: `id`, and optional `title`, `url` and `ended_at`. |
| `participants` | No | The people and AI agents in the session. See 3.1. |
| `decider` | No | The participant ID of the person who decides when the group does not agree. |
| `parents` | No | The material and the earlier version that this version came from. See [section 8](#8-versions-and-parents). |
| `id_counters` | No | The highest number used for each item prefix. See [section 7](#7-id-counters). |
| `items` | Yes | The items, in display order. The list can be empty. |
| `created_at` | Yes | When this version was created. An RFC 3339 date and time. |
| `finalized_at` | If `final` | When this version became final. |

Known kinds:

| Kind | Content | Markdown file |
|---|---|---|
| `intent` | Why the work exists and how the team knows it is done | `INTENT.md` |
| `spec` | The behavior that the work must have | `SPEC.md` |
| `agent_rules` | Rules for agents that work in a project | A section of `AGENTS.md` |
| `critique` | Problems that a team found in an input | `CRITIQUE.md` |
| `glossary` | Terms with agreed meanings | `GLOSSARY.md` |

A new kind does not need a new format version. The schema accepts all kinds
that match the pattern. The maintainers plan the kinds `ritual_plan`,
`handoff_brief` and `drift_report`, but did not define them yet.

`kind` and `method` are separate fields because a different method can make the
next version of an artifact.

`method` and `session` are for tools that lead structured sessions, for
example a facilitated workshop. A person who writes or edits a document by hand
does not write these fields.

### 3.1 Participants

A participant has three fields, and no others:

| Field | Meaning |
|---|---|
| `id` | A local ID: `P` and a positive integer, for example `P1`. It exists only for references inside the document. |
| `name` | A display name, 1 to 100 characters. |
| `kind` | `human` or `ai`. |

A document must not contain personal identifiers, for example an email address
or an account ID. Teams commit these files to repositories, and some
repositories are public.

### 3.2 Extension keys

The document and each item accept keys that start with `x-`, for example
`x-tracker`. A tool can store its own data in these keys. Other tools keep them
when they copy an item, and can ignore them.

Every other unknown key makes the document invalid. With this rule, a tool
can find typing errors, for example in a document that a language model helped
to write.

## 4. Items

### 4.1 Fields of every item

| Field | Required | Meaning |
|---|---|---|
| `id` | Yes | The item ID. The prefix must match the type. See [section 6](#6-item-ids-and-reference-strings). |
| `type` | Yes | One of the twelve item types. |
| `text` | Yes | One statement in plain text, 1 to 2000 characters. |
| `status` | Yes | `proposed`, `accepted` or `rejected`. |
| `detail` | No | More information, in Markdown. |
| `evidence` | No | A list of evidence entries. See 4.4. |
| `refs` | No | A list of links to other items. See [section 5](#5-links-between-items). |
| `proposed_by` | No | The participant ID of the person or agent that proposed the item. |
| `ratification` | No | Vote counts: `yes`, `no` and `eligible`, each an integer of 0 or more. |

A rejected item stays in the version, so that the record shows what the team
decided against. An agent must not act on a rejected item.

### 4.2 The twelve item types

| Prefix | `type` | Meaning |
|---|---|---|
| `G` | `goal` | Why the work exists: the problem or the outcome that it serves. |
| `S` | `success_signal` | How the team knows that a goal is met. |
| `FR` | `requirement` | A behavior that the system must have. |
| `ST` | `story` | A requirement told from the view of a user. |
| `C` | `constraint` | A rule about how to do the work. |
| `A` | `assumption` | Something that the team takes as true without a check, or a fact about the domain. |
| `N` | `non_goal` | Something that the work will not do. |
| `R` | `risk` | A problem that can occur. |
| `Q` | `open_question` | A question that the team did not answer. |
| `D` | `decision` | A choice that the team made. |
| `T` | `term` | A word with an agreed meaning, and its names in the code. |
| `CR` | `critique` | A problem that the team found in an input or in released work. |

Each type has its own fields, in addition to the fields of every item. A field
of one type is not allowed on an item of another type.

#### Goal (`G`)

A goal states the purpose of this change in terms that a person can act on,
for example "exists to recover a compromised account". It is not a broad
objective such as "improve security".

| Field | Meaning |
|---|---|
| `for` | Who benefits. |

#### Success signal (`S`)

A goal says why. A success signal says how the team knows that the goal is
met. A success signal usually links to its goal with `verifies`.

| Field | Meaning |
|---|---|
| `verification` | How a person or an agent can test the signal. |

#### Requirement (`FR`)

A requirement can also be an invariant: a property that must always be true,
for example "the output never contains unbalanced tags".

| Field | Meaning |
|---|---|
| `priority` | `must`, `should` or `could`. |
| `examples` | A list of examples. See 4.3. |

#### Story (`ST`)

A story links to its requirement with `refines`.

| Field | Meaning |
|---|---|
| `acceptance_criteria` | A list of strings. |
| `examples` | A list of examples. See 4.3. |

#### Constraint (`C`)

A constraint applies to this work or to the whole project.

| Field | Required | Meaning |
|---|---|---|
| `modality` | Yes | `always`, `never`, `ask_first`, `prefer` or `avoid`. |
| `rationale` | No | Why the rule exists. |
| `scope` | No | A list of places where the rule applies, for example paths, areas or "this work only". |
| `enforced_by` | No | The check or hook that enforces the rule. If this field is absent, only the agent enforces the rule. |
| `approver` | For `ask_first` | Who the agent asks: a role or a participant ID. |
| `bring` | No | A list of things that the agent shows the approver, for example a plan. |

The modalities:

- `always` and `never` are rules with no exceptions.
- `prefer` and `avoid` are defaults. An agent can break them if it gives a
  reason.
- `ask_first` means that the agent stops and asks before it acts. The
  constraint must have an `approver`. It can have `bring`.

Only `ask_first` constraints can have `approver` or `bring`.

#### Assumption (`A`)

An open question has no answer yet. An assumption has a provisional answer that
someone must confirm.

| Field | Meaning |
|---|---|
| `confirmation` | `unconfirmed`, `confirmed` or `refuted`. If the field is absent, the value is `unconfirmed`. |
| `owner` | The participant ID of the person who confirms or refutes the assumption. |
| `confirm_by` | The date by which the owner does this. An RFC 3339 full date, for example `2026-11-20`. |

#### Non-goal (`N`)

| Field | Meaning |
|---|---|
| `reason` | Why the work does not include this. |
| `deferred` | `true` means that the work does not include this now, but can include it later. |

#### Risk (`R`)

A risk links with `threatens` to what it threatens.

| Field | Meaning |
|---|---|
| `likelihood` | `low`, `medium` or `high`. |
| `impact` | `low`, `medium` or `high`. |
| `mitigation` | What makes the risk smaller. |
| `owner` | A participant ID. |

#### Open question (`Q`)

| Field | Meaning |
|---|---|
| `owner` | A participant ID. |
| `blocking` | `true` if the work cannot continue without an answer. |
| `options` | A list of possible answers. |
| `answer` | The answer, when the team has one. |

#### Decision (`D`)

A decision links with `resolves` to the question or critique that it settles.

| Field | Meaning |
|---|---|
| `rationale` | Why the team chose this. |
| `alternatives` | A list of the options that the team did not choose. |
| `consequences` | A list of results of the decision. |
| `decided_by` | A participant ID. |

#### Term (`T`)

The `text` of a term is the word itself.

| Field | Required | Meaning |
|---|---|---|
| `definition` | Yes | What the word means. |
| `aliases` | No | A list of other words for the same thing. |
| `code_names` | No | A list of identifiers in the code for this term. |

#### Critique (`CR`)

| Field | Required | Meaning |
|---|---|---|
| `severity` | Yes | `blocker`, `major`, `minor` or `note`. |
| `category` | Yes | See the list below. |
| `evidence` | Yes | At least one evidence entry. |
| `suggestion` | No | What the critic proposes. |
| `target` | No | What the critique is about. |
| `resolution` | No | What the team decided to do. A critique with no resolution is open. |

The categories are `ambiguity`, `gap`, `conflict`, `untestable`, `incorrect`,
`unstated_assumption`, `scope_creep`, `over_specified` and `other`. `incorrect`
means that the input contradicts the code or a known fact.

The `target` has an `item` or a `section`, or both:

- `item`: an item ID in an input artifact. Add `artifact` and `version` to name
  the artifact.
- `section`: the name of a section of an external input.

The `resolution` has these fields:

| Field | Required | Meaning |
|---|---|---|
| `outcome` | Yes | `open`, `fix_spec`, `fix_code`, `accept_risk` or `defer`. |
| `note` | No | More about the outcome. |
| `decided_by` | No | A participant ID. |

`fix_code` means that the code is wrong and the spec is right. If the team
thinks that a critique is wrong, the team gives the critique the status
`rejected`.

### 4.3 Examples

An example belongs to a requirement or a story. It has two fields:

| Field | Required | Meaning |
|---|---|---|
| `text` | Yes | The example. |
| `kind` | No | `normal` (the usual case), `edge` (a boundary case) or `forbidden` (what must not happen). If the field is absent, the value is `normal`. |

### 4.4 Evidence

Each evidence entry has a `kind`. The other fields depend on the kind.

| `kind` | Required fields | Optional fields | Meaning |
|---|---|---|---|
| `quote` | `text` | `from`, `location` | Text from an input. `from` can have `artifact`, `version`, `item` and `title`. |
| `code` | `path`, `line_start` | `repo`, `line_end`, `commit`, `snippet` | Lines in a repository. `commit` is a hex hash of 7 to 64 characters. |
| `discussion` | `text` | `speaker` | What someone said in the session. `speaker` is a participant ID. |
| `link` | `uri` | `title` | A web page or another resource. |

A tool that writes a `snippet` must remove secrets from it first.

## 5. Links between items

A ref goes from the item that contains it to the linked item. It has these
fields:

| Field | Required | Meaning |
|---|---|---|
| `item` | Yes | The ID of the linked item. |
| `artifact` | No | The artifact ID, if the linked item is in another artifact. |
| `version` | No | The version of that artifact. A ref with `version` must have `artifact`. |
| `rel` | No | How the two items relate. |

| `rel` | The item that contains the link… | Example |
|---|---|---|
| `refines` | gives more detail about the linked item. | `ST1` refines `FR1` |
| `derived_from` | comes from the linked item. | `FR2` is derived from `G1` |
| `depends_on` | needs the linked item to be true or done. | `FR3` depends on `A1` |
| `threatens` | can stop the linked item. | `R1` threatens `FR1` |
| `mitigates` | makes the linked risk smaller. | `C2` mitigates `R1` |
| `resolves` | settles the linked question or critique. | `D1` resolves `Q1` |
| `verifies` | tests the linked item. | `S1` verifies `G1` |
| `supersedes` | replaces the linked item, which the team removed. | `FR4` supersedes `FR2` |
| `contradicts` | cannot be true together with the linked item. | `A2` contradicts `A1` |
| `relates_to` | has another relation to the linked item. | |

A ref can point to an item that an earlier version removed. This is normal for
`supersedes`.

## 6. Item IDs and reference strings

1. An item ID is a type prefix and a positive integer with no leading zero,
   for example `S1` or `CR12`. Each prefix has its own numbers.
2. Software assigns item IDs. A language model or a person never chooses an
   ID. A tool assigns IDs with the counters in [section 7](#7-id-counters).
3. An ID belongs to one item for the life of the artifact, in all versions. If
   the text of the item changes, the ID stays the same.
4. An ID is never used again. If version 3 removes `S2` and the highest
   success signal ever used is `S4`, the next success signal is `S5`. Gaps in
   the numbers are normal.
5. If the meaning of an item changes, the team removes the old item and adds a
   new item with a new ID. The new item links to the old one with
   `supersedes`.
6. The order of `items` is the display order. A change of order does not change
   the IDs.
7. Item IDs are unique in a version.

Inside one document, the item ID is enough, for example `CR3`. Outside the
document, for example in Markdown, commit messages and tickets, use a reference
string:

```
<artifact id>[@<version>]#<item id>
```

For example `pa_7Hk2mQ9xR4tV8wZ1@2#CR3`. A reference string without
`@<version>` points to the item in the latest final version of the artifact.

## 7. ID counters

`id_counters` contains the highest number ever used for each item prefix in the
artifact, in all versions, for example `{"S": 4, "CR": 7}`. If a prefix is
not in `id_counters`, its counter is 0. With the counters, a tool can assign
IDs without a server.

To add an item, a tool does these steps:

1. Read the counter for the prefix of the item type.
2. Give the item the prefix and the counter plus 1.
3. Write the new counter back into the document.

If a tool does not write the counter back, the next tool can give the same ID
to a different item.

Each counter must be equal to or more than the highest number of its prefix in
`items`. A counter can be higher, because items that earlier versions removed
also used numbers.

## 8. Versions and parents

### 8.1 Versions

1. An artifact has one or more versions. Each version is a full document.
2. A version starts as `draft`. The team can change a draft. When the method
   ends, the version becomes `final` and gets `finalized_at`. A final version
   never changes.
3. To change a final artifact, a tool makes version n+1. The new draft starts
   with the items of version n and their IDs. It has the parent
   `{"rel": "previous_version", "artifact": "<same id>", "version": n}`.
4. Version 1 has no `previous_version` parent. Every later version has exactly
   one.
5. Version numbers increase by one. An artifact has no branches. An artifact
   has at most one draft at a time.
6. If a second team wants to change an artifact while a draft exists, it starts
   a new artifact. The new artifact has the latest final version as an `input`
   parent.

### 8.2 Parents

A parent has one of two forms.

An artifact parent is a version of an OpenSkopos artifact:

| Field | Required | Meaning |
|---|---|---|
| `rel` | Yes | `previous_version`, `input` or `replaces`. |
| `artifact` | Yes | The artifact ID. |
| `version` | Yes | The version. |
| `kind` | No | The kind of that artifact. |
| `title` | No | The title of that artifact. |

An external parent is material that is not an OpenSkopos document:

| Field | Required | Meaning |
|---|---|---|
| `rel` | Yes | Always `input`. |
| `source` | Yes | The material. See the next table. |

| `source` field | Required | Meaning |
|---|---|---|
| `kind` | Yes | `pasted`, `url`, `repo_file`, `ticket` or `document`. |
| `title` | Yes | A title for the material. |
| `uri` | No | Where the material is. |
| `repo`, `path`, `commit` | No | Where the file is in a repository. |
| `digest` | No | `sha256:` and the hex SHA-256 hash of the text that the team used. |

`previous_version` names the version that this version changes. It has the
same artifact ID. `input` names material that the method used. With the
`digest`, a tool can find if an input changed after the session.

`replaces` names an artifact version that a compaction or merge replaces:

- When `artifact` is a different artifact, this document continues the work
  of that version, and that version is the last one of the replaced artifact.
  The named version must be final. A tool must not make a new version of a
  replaced artifact.
- When `artifact` is this same artifact (alongside `previous_version` to the
  same version), this version is a compaction of the previous version. Items
  that the compaction left out because they were already rejected or settled
  keep their prior state in history instead of becoming `dropped`.

### 8.3 Reading a history (informative)

This section does not add rules. It says how a tool can read several
documents as one history, so that tools give the same answer.

1. Put the documents of each artifact in a chain, in version order. If a
   version is missing, report it as a warning, and compare the versions on
   each side of the gap.
2. Put an artifact before the artifacts that have one of its versions as an
   `input` or `replaces` parent. This shows a hand-over (8.1.6) or compaction
   in the order in which it happened.
3. Compare each pair of consecutive versions by item ID. An item is
   added, changed, superseded or dropped, as in this table.

   | Change | In the older version | In the newer version |
   |---|---|---|
   | added | No item with the ID. | An item with the ID. |
   | changed | An item with the ID. | An item with the ID and a different field. A different order of items or refs is not a change. |
   | superseded | An item with the ID. | No item with the ID, and an item that is not rejected links to it with `supersedes`. |
   | dropped | An item with the ID. | No item with the ID, and no item supersedes it. |

4. Join the changes of each item into one timeline. A change of `status` is a
   change of a field, so the timeline shows when the team accepted or
   rejected the item.
5. Follow refs with `artifact` across chains. When an item that is not
   rejected in the latest version of its artifact supersedes an item of
   another artifact, the other item is superseded too.
6. Follow `replaces` parents and `derived_from` refs across compactions:
   - When an artifact is replaced by another artifact (a `replaces` parent),
     an item of the replaced artifact that an item of the new artifact derives
     from (or that a moved term derives from) is `carried` unless a later
     item supersedes the carried chain. If any item downstream along the
     `derived_from` chain is superseded, the earlier carried item is
     `superseded` by the same replacing item.
   - When a version has a `replaces` parent to its own `previous_version`
     (a compacted next version), an item removed in that version keeps its
     state if it was carried into another artifact (`carried`), was already
     `rejected`, or was settled (an accepted answered question, a critique
     with a non-open resolution, or a refuted assumption). Only an unsettled
     accepted or proposed item removed with no superseder or carrying item is
     `dropped`.

The state of an item is its state in the latest version of its artifact:

| State | Meaning |
|---|---|
| in force | The item is accepted, and no item supersedes it. |
| proposed | The item is proposed. The team has not decided. |
| rejected | The item is rejected. It stays in the record. |
| superseded | An item that is not rejected supersedes it, directly or through a carried item. |
| carried | A compaction carried the item into another artifact via `derived_from`. |
| dropped | A version removed the item, and no item supersedes or carries it. |

The cases in `conformance/history/` show a chain of three versions, a
hand-over to a second artifact and a missing version.

### 8.4 Merging two documents (informative)

This section does not add rules. An artifact has no branches, so two drafts
of the same work are two documents, for example two sessions or two agent
runs from the same input. A tool can merge them into one valid document with
no change to the format:

1. The team picks one document as main. The result is the next version of
   main, as a draft. It has a `previous_version` parent to main and an
   `input` parent to the other document.
2. The tool pairs the items that are the same item. If the team has the
   common earlier version (the base), an item is the same item in both
   documents when both have an ID of the base. Without a base, a tool can
   propose pairs of items of the same type with similar text, and people
   confirm or split them.
3. A field that only one document changed since the base merges by itself.
   Without a base, a paired item merges by itself only if the two items are
   the same.
4. An item of the other document that comes into the result as a new item
   gets a new ID from the counters of main (section 7), so IDs never
   collide. It gets a `derived_from` ref with `artifact` and `version` to
   the item that it comes from. Refs to it are rewritten to the new ID.
5. A conflict is when both documents changed an item in different ways, or
   when one document changed an item that the other document removed or
   superseded. Superseding an item is a change of it. This includes
   superseding it with more than one item, or with an item that a document
   already had. All items involved stay, as `proposed`. Items of main keep
   their IDs. Each item of the other document has a `contradicts` ref to
   each item of main that it conflicts with. If a document links an item
   that it already had as the replacement, the version of that item in the
   other document comes in as an item of the other document.
6. To resolve a conflict, the team accepts the items of one document and
   rejects the items of the other. The rejected items stay in the record. A
   tool should not finalize a version while an item from a merge conflict
   is still `proposed`. This is a rule for merge tools, not for documents.
7. Envelope fields, such as `title` and `summary`, keep the values of main.

The cases in `conformance/merge/` show a clean merge with a base, a conflict
of two changes, a conflict of a change and a supersede, two documents that
add the same ID, two drafts with no base, two documents that supersede the
same item in different ways, and a document that splits an item that the
other document superseded.

## 9. Rules that the schema cannot check

JSON Schema cannot express these rules. A tool that writes a document must
make sure that they are true. A tool that validates a document must report
each one that is false. The conformance cases use the names in the first column.

| Name | Rule |
|---|---|
| `unique-item-ids` | No two items in a version have the same ID. |
| `counters-cover-items` | For each prefix in `items`, the counter in `id_counters` is equal to or more than the highest number of that prefix. A missing counter is 0. |
| `previous-version-same-artifact` | A `previous_version` parent has the same artifact ID as the document. |
| `previous-version-one-less` | A `previous_version` parent has the version of the document minus 1. |

One more rule needs the earlier versions of the artifact: an ID that an
earlier version used for one item is never used for a different item. A tool
that has the earlier versions must make sure that this is true.

## 10. Markdown

Markdown is the format for people who write documents by hand. A Markdown file
contains every field of the document, so a tool can convert a document to
Markdown and back with no loss of data. A person can also start a document in
Markdown, with no other file.

A reader of Markdown is generous. It accepts many ways to write the same thing
(10.5). It adds only bookkeeping fields, such as the artifact ID, and never
content. It stops with an error only when it cannot make a valid document
(10.6).

### 10.1 Layout

A Markdown file has these parts, in this order:

1. Front matter (optional): YAML between two `---` lines. It contains the fields
   of the document in [section 3](#3-the-document), with the same names and
   structure as in JSON. The key for `$schema` is `schema`. The title, the
   summary and the items are not in the front matter.
2. The title, as an H1: `# <title>`.
3. The summary (optional): the text between the H1 and the first H2.
4. One H2 section for each item type that has items, with these names in this
   order: Goals, Success signals, Requirements, Stories, Constraints,
   Assumptions, Non-goals, Risks, Open questions, Decisions, Terms, Critiques.
5. The section `## From other artifacts` (optional, see 10.7).

A short example:

```markdown
---
schema: https://openskopos.org/schema/artifact/0.3.json
id: pa_7Hk2mQ9xR4tV8wZ1
version: 1
kind: intent
status: draft
id_counters:
  G: 1
  C: 1
created_at: '2026-11-05T09:00:00Z'
---

# Self-serve plan downgrades

Customers want to pay less without talking to support.

## Goals

- G1: Customers can lower their bill without waiting for support.
  - for: Org admins on monthly plans

## Constraints

- C1: Ask before adding a database migration.
  - modality: ask_first
  - approver: Tech lead
  - bring: The migration
  - bring: A rollback plan
```

### 10.2 Items

Each item is a list item:

```
- <id>: <text>
```

The fields of the item follow as nested list items, indented by two spaces:

```
  - <key>: <value>
```

If a field has fields of its own, for example an evidence entry, these fields
are list items, indented by two more spaces.

The `detail` of an item comes after a blank line, indented by two spaces. It
continues until the next item. It can contain any Markdown, for example
lists.

```markdown
- FR3: The seat count never goes below zero.
  - priority: should

  An invariant. A property-based test fits it.
```

### 10.3 Where each field goes

| Field | In Markdown |
|---|---|
| `id`, `text` | The item line: `- FR1: The billing page lets an admin pick a plan.` |
| `type` | The H2 section of the item. |
| `status` | `- status: proposed` or `- status: rejected`. An item with no status line is accepted. |
| A field with one value | `- <field>: <value>`, for example `- priority: must` or `- deferred: true`. |
| A field with a list of strings | One line for each value, with these keys: `ac` (`acceptance_criteria`), `scope`, `bring`, `option`, `alternative`, `consequence`, `alias`, `code_name`. |
| `examples` | One line for each example. The key is the kind: `example` (no kind), `normal`, `edge` or `forbidden`. |
| `target` | `- target: <item>` for an item, or `- target: <section name>` for a section. For both, the section goes on a nested `- section:` line. |
| `resolution` | `- resolution: <outcome>`, with nested `- note:` and `- decided_by:` lines. |
| `refs` | One line for each ref: `- <rel>: <item>`, for example `- refines: FR1`. A ref with no `rel` uses `- ref: <item>`. |
| `evidence` | `- evidence:`, with one nested entry for each piece of evidence (see below). |
| `proposed_by` | `- proposed_by: P3` |
| `ratification` | `- votes: 2 yes, 0 no, 2 eligible` |
| `x-` keys | `- x-<name>: <value>`. A writer writes a value that is not a string as JSON. |
| `detail` | Paragraphs after a blank line (10.2). |

In this table, `<item>` is an item ID, such as `FR1`, or a reference string to
an item in another artifact, such as `pa_7Hk2mQ9xR4tV8wZ1@2#FR1`.

Evidence entries:

```markdown
  - evidence:
    - quote: Retry each failed charge up to three times.
      - from: Payment retry spec
      - location: Retry policy
    - code: lib/billing/retry.ex
      - repo: acme/billing
      - lines: 41-48
      - commit: a1b2c3d
    - discussion: Support finds out from the customer today.
      - speaker: P2
    - link: https://example.com/incidents/42
      - title: Incident 42
```

The `from` of a quote is a title, or a reference string to an item. If it has
both, the title goes on a nested `- title:` line.

### 10.4 Writing Markdown

A writer uses the layout in 10.1 to 10.3:

- It writes the front matter fields in the order of the table in
  [section 3](#3-the-document), then the `x-` keys.
- It writes the status line of an item first. Then it writes the fields of the
  type in the order of the tables in [section 4](#4-items), then refs,
  evidence, `proposed_by`, votes and `x-` keys, and then the detail.
- In each section, the items are in the order of `items` in the document.
- It replaces a line break in a text or a value with one space.
- It does not write a section with no items.
- It puts a blank line between two items only when one of them has a detail.

Markdown does not keep the order of items between types. A reader puts the
items in the order of the sections. Two documents that differ only in this
order are the same.

### 10.5 Reading Markdown

A reader accepts all of the following. These rules exist so that a person who
writes by hand does not get many errors.

Front matter and the file:

- The front matter is optional. If a bookkeeping field is not there, the
  reader adds it: `schema` with the URL of format 0.3, `id` with a new
  artifact ID, `version` with 1, `status` with `draft` and `created_at` with
  the current time.
- If there is no `kind`, the reader takes it from a file name in capital
  letters. For example, the kind of `INTENT.md` is `intent`.
- The reader accepts `schema` and `$schema`, and a `title` in the front matter
  if the file has no H1.
- If a YAML value has the wrong type for its field, and the change is exact,
  the reader changes it. For example, a session ID of `4907` becomes `"4907"`,
  and a YAML date becomes its text.

Sections:

- The reader ignores case, `-` and `_`, singular and plural, and words in
  parentheses. `## Success Signals (S)` and `## success signal` are the same
  section. The reader also accepts the type name, such as `open_question`.
- The reader also accepts these names: `Out of scope` (Non-goals), `User
  stories` (Stories), `Functional requirements` (Requirements), `Questions`
  (Open questions), `Glossary` (Terms), `Findings` (Critiques), `Rules` and
  `Boundaries` (Constraints), `Success criteria` (Success signals).
- H3 and smaller headings inside a section only group items. The reader
  ignores them.

Items:

- An item can start with `-`, `*`, `+`, `1.` or `1)`.
- An item ID can be written `G1:`, `G1.`, `G1 -`, `**G1**:` or `[G1]`, in
  capital or small letters. An item can also have no ID, or start with
  `new:`.
- An indented line immediately after the item line continues the text of the
  item, if the line is not a list item.

Fields:

- The reader ignores case in keys, and treats spaces, `-` and `_` as the same.
  It accepts the singular and the plural of a key, for example `option` and
  `options`.
- It also accepts these keys: `acceptance criteria` and `criterion` for `ac`,
  `also called` for `alias`, `in code` for `code_name`, `by` for
  `proposed_by`, `due` for `confirm_by`, `vote` for `votes`, `related to` for
  `relates_to`, `said` for `discussion` and `url` for `link`.
- A list field can repeat its key, or have the values as nested list items
  under one key line.
- An example can be nested under an `examples` line. A nested example can
  start with its kind, for example `- edge: 12 seats in use.`
- The reader ignores case, spaces and `-` in a value from a fixed list:
  `Ask first` becomes `ask_first`.
- A boolean can be `true`, `false`, `yes` or `no`.
- Code evidence can have its lines in the path, for example
  `- code: lib/billing/retry.ex:41-48`.
- Votes can also be nested lines: `- yes: 2`, `- no: 0`, `- eligible: 2`.

Item IDs:

1. The reader keeps each written ID that has the prefix of its section, if it
   is the first item with that ID.
2. Each counter starts at the higher of its value in `id_counters` and the
   highest written ID of its prefix.
3. Each other item gets the next ID from the counter of its prefix, in the
   order of the file (see [section 7](#7-id-counters)).
4. The reader writes `id_counters` if the document has items.

### 10.6 Warnings and errors

The reader reports a warning and continues in these cases:

| Case | What the reader does |
|---|---|
| A written ID has the prefix of another type. | The item gets a new ID. |
| A written ID appears a second time. | The second item gets a new ID. |
| An unknown key in the front matter or in an item. | It keeps the value as an `x-` key, for example `x-colour`. |
| An unknown H2 section. | It ignores the section. |
| Text that is not in an item. | It ignores the text. |
| A nested list item with no key. | It ignores the line. |

The reader reports an error and makes no document in these cases. Each error
names the line and says what to write:

- The front matter is not valid YAML, or it has no closing `---`.
- The file has no title.
- The reader cannot find the kind.
- A value is not in the fixed list of its field, or a boolean is not `true`
  or `false`.
- A ref is not an item ID or a reference string.
- A field with one value appears twice in an item.
- An evidence entry has an unknown kind, or an evidence entry, a target or a
  resolution has an unknown key.
- Code lines are not a number or a range such as `41-48`.
- A resolution has no outcome, or the votes do not have yes, no and eligible.
- The document is not valid against the schema or the rules in
  [section 9](#9-rules-that-the-schema-cannot-check). For example, a
  constraint has no modality, or a critique has no evidence.

### 10.7 Material from other artifacts

A writer can copy material from other artifacts into a Markdown file, so that
an agent that reads the file does not need other files. A reader ignores this
material: it reads nothing from `## From other artifacts` to the next H2 or
the end of the file.

If the writer has the documents, it copies:

1. The accepted terms of each `glossary` artifact that the document has as an
   `input` parent.
2. The accepted constraints of each `agent_rules` artifact that the document
   has as an `input` parent.
3. Each item in another artifact that an item of the document refers to with a
   ref that has `artifact` and `version`. It copies each item one time only.

The material has one H3 for each source artifact and item type:

```
### <section name> from <title> (<artifact id>@<version>)
```

The H3 headings for items 1 and 2 come first, in the order of the parents.
The H3 headings for item 3 follow, in the order of the item types. Each copied
item has the layout of 10.2, with the reference string in place of the ID:

```markdown
### Terms from Billing glossary (pa_9Lp4Wd7Ks2Hq6Nb3@1)

- pa_9Lp4Wd7Ks2Hq6Nb3@1#T1: Seat
  - definition: One user who can sign in to an org.
  - code_name: Billing.Seat
```

A copy is a snapshot. If the glossary changes, the file shows the old terms
until a tool writes it again. To change a copied item, change it in its own
artifact.

### 10.8 Editing a stored version

A tool that stores documents can read an edited Markdown file of a stored
version. The content of a document is all of it except `version`, `status`,
`parents`, `created_at`, `finalized_at`, `method` and `session`.

- If the stored version is final and the content did not change, nothing
  changes.
- If the stored version is final and the content changed, the tool stores
  version n+1 as a draft (see [section 8](#8-versions-and-parents)). Its first
  parent is a `previous_version` parent for version n. The other parents come
  from the file. It has no `finalized_at`, `method` or `session`, because
  these describe how version n was made. `created_at` is the current time.
- If the stored version is a draft, the document from the file replaces the
  draft. It keeps the version number.

## 11. Glossaries

A glossary is an artifact of kind `glossary`. Its items are terms (`T`).

- The team sets the scope of a glossary in its title and summary: a company, a
  project, or one area of a project. The format does not model a hierarchy of
  glossaries.
- An artifact can pin several glossaries as `input` parents. Each parent names
  the version of the glossary that the artifact used.
- If two pinned glossaries define the same term in different ways, tools show
  the conflict. They do not choose one of the definitions.
- A Markdown file can copy the accepted terms of the pinned glossaries (see
  10.7), so that an agent knows what each word means.

A later format version can add an optional `scope` field to the envelope, if
teams need the scope as data.

## 12. Format versions

The `$schema` URL of a document names its format version:

```
https://openskopos.org/schema/artifact/<format version>.json
```

- The format stays at 0.x while early users try it. The first version is 0.1.
- Each 0.y version can have breaking changes. [CHANGELOG.md](../CHANGELOG.md)
  lists each breaking change. The reference implementation will migrate
  documents to the new version.
- From 1.0, a minor version (1.0 to 1.1) only adds things: optional fields,
  item types or enum values. A major version (2.0) is a breaking change.
- The maintainers publish a schema version with the git tag
  `schema-<version>`, for example `schema-0.1`. The site then serves the file
  as it was at the tag. Before the tag exists, the version is a draft and can
  change.
- A published schema file never changes. CI fails if it changes. To make a
  change, the maintainers publish a new file with a new version.

The schema for 0.3 accepts all 0.y URLs in `$schema`, so that a 0.3 tool can
read a document of a later 0.y version and report what it does not know.

Format 0.3 adds the `replaces` parent `rel`, which a 0.2 validator rejects. A
document of format 0.1 or 0.2 is a valid document of format 0.3 when its
`$schema` is the URL of 0.3.

## 13. Conformance

The JSON Schema and the conformance cases in [`conformance/`](../../conformance/)
define correct behavior. If an implementation passes all cases, it is correct.
The programming language is not important. A tool that validates documents
must:

- Accept every document in `conformance/valid/`.
- Reject every document in `conformance/invalid/`, for the reason in its index
  entry.

A tool that reads or writes Markdown must also pass the cases in
`conformance/markdown/`. Two documents are equal if they are equal when you
ignore the order of keys and the order of items between types.

- `round-trip/`: the result of reading `document.md` is `document.json`. If a
  tool writes `document.json` and reads the result, it gets `document.json`
  again. A writer does not need to make the same bytes as `document.md`.
- `generous/`: the result of reading the hand-written file is `expected.json`.
  If the file has no `id` or no `created_at`, the comparison ignores that
  field.
- `next-version/`: the result of reading `edited.md` against the stored
  version `stored.json` (10.8) is `expected.json`. If the version number
  changes, the comparison ignores `created_at`.
- `invalid/`: the reader reports an error.

The index of the Markdown cases states the number of warnings for each
generous case. A reader can use its own words for its warnings.

A tool that reads a history (8.3) can also use the cases in
`conformance/history/`. Each case has documents in any order and an
`expected.json` with the chains and their versions, the number of warnings,
and for each item, as `<artifact id>#<item id>`, its state, its changes as
`[version, change]` pairs, and the items that supersede it. A change is
`added`, `changed`, `superseded` or `dropped`, or `seen` for an item in the
first version given of a chain that does not start at version 1.

A tool that merges documents (8.4) can also use the cases in
`conformance/merge/`. Each case has `main.json`, `other.json`, `base.json`
if the documents have a base, and `expected.json`, the result. The index
gives the conflicts and the items of the other document with their new IDs.
The comparison ignores `created_at`.
