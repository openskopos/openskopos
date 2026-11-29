# 2. Install and first document

Mateo (product manager) and Priya (software engineer) are starting work on
self-serve plan downgrades for their billing service. Before anyone writes code
or prompts a coding agent, they want one small document that records why the
change exists, what it must do, and which questions are still open.

## Install `skopos`

Priya installs the CLI with Homebrew on macOS or Linux:

```bash
brew install openskopos/tap/skopos
```

Other ways to install `skopos`:

- Shell script (macOS or Linux):
  `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/openskopos/openskopos/releases/latest/download/skopos-installer.sh | sh`
- Cargo (Rust): `cargo install --locked skopos`
- Node (no install needed): `npx @openskopos/cli check FILE`

See [Install the skopos tool](../install.md) for Windows PowerShell and binary
downloads. Check that the tool works:

```bash
skopos --version
```

## Write a first document without inventing IDs

OpenSkopos supports JSON, YAML, and Markdown. People never have to invent an
artifact ID (`pa_…`), number participants (`P1`, `P2`), or track item counters
by hand.

Priya creates `intent.skopos.yaml` with no `id` fields and no `id_counters`.
Where a field names a person (`decider`, `approver`, `owner`), she simply
writes Mateo or Priya:

```yaml
$schema: https://openskopos.org/schema/artifact/0.3.json
version: 1
kind: intent
title: Self-serve plan downgrades
status: draft
participants:
- name: Mateo
  kind: human
- name: Priya
  kind: human
decider: Mateo
items:
- type: goal
  text: No user loses access by surprise when an org moves to a smaller plan.
  status: accepted
  for: Members of orgs that downgrade
- type: requirement
  text: A plan change that leaves too many seats active shows a warning.
  status: proposed
  priority: must
- type: constraint
  text: Ask before changing billing database tables.
  status: accepted
  modality: ask_first
  approver: Priya
- type: open_question
  text: Do guest accounts count toward the seat limit?
  status: proposed
  owner: Mateo
created_at: "2026-11-11T09:00:00Z"
```

## Assign all IDs in one command

Priya runs `skopos ids` on the file:

```bash
skopos ids intent.skopos.yaml
```

```text
intent.skopos.yaml: /id gets pa_4Hs8Lm2Qx6Vr9Tc3, /participants/0 gets P1, /participants/1 gets P2, /items/0 gets G1, /items/1 gets FR1, /items/2 gets C1, /items/3 gets Q1, id_counters changes
```

`skopos ids` fills in every missing ID in one pass, resolves unambiguous
participant names (`Mateo` to `P1`, `Priya` to `P2`), writes `id_counters`, and
formats the file into standard key order. It never overwrites an existing ID.

Here is `intent.skopos.yaml` after running `skopos ids`:

```yaml
$schema: https://openskopos.org/schema/artifact/0.3.json
id: pa_4Hs8Lm2Qx6Vr9Tc3
version: 1
kind: intent
title: Self-serve plan downgrades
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
items:
- id: G1
  type: goal
  text: No user loses access by surprise when an org moves to a smaller plan.
  status: accepted
  for: Members of orgs that downgrade
- id: FR1
  type: requirement
  text: A plan change that leaves too many seats active shows a warning.
  status: proposed
  priority: must
- id: C1
  type: constraint
  text: Ask before changing billing database tables.
  status: accepted
  modality: ask_first
  approver: P2
- id: Q1
  type: open_question
  text: Do guest accounts count toward the seat limit?
  status: proposed
  owner: P1
created_at: "2026-11-11T09:00:00Z"
```

Later, whenever Priya adds a new item or participant without an `id`, running
`skopos ids intent.skopos.yaml` again gives only the new entries their next
available IDs and leaves every existing ID untouched.

## Check the document

Priya validates the file against the JSON Schema and the extra rules in section
9 of the specification:

```bash
skopos check intent.skopos.yaml
```

```text
1 file: no problems.
```

## Auto-fixing common mistakes

Suppose Mateo edits the YAML by hand, writes `status: Accepted` with a capital
letter, and adds a new item that accidentally reuses `FR1`. Running
`skopos check` pinpoints each error and prints a plain-English hint:

```text
intent.skopos.yaml: /items/1/status: "Accepted" is not one of ["proposed", "accepted", "rejected"]
  FR1 has the status "Accepted". Use proposed, accepted or rejected.
intent.skopos.yaml: /items/4/id: the item ID FR1 is also the ID of /items/1 [unique-item-ids]
  Two items have the ID FR1. Give the second one a new ID, such as FR2.
```

For errors that need no human choice, `skopos check --fix` repairs the file in
place and writes it in standard key order:

```bash
skopos check --fix intent.skopos.yaml
```

Any error that needs a human decision (such as a missing `modality` on a
constraint) stays in the output with exit code 1 until someone fixes it.

## Keep files tidy in Git

Run `skopos fmt` to write JSON or YAML in standard key order so Git diffs stay
small and readable. In CI, `skopos fmt --check` and `skopos check` catch
formatting drift and invalid edits before merge.

In the next chapter, Mateo edits the document in Markdown without touching YAML
or JSON.
