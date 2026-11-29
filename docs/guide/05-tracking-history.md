# 5. Tracking history

Four months into the project, Devon joins the billing team. He reads code that
blocks plan downgrades and finds a commit message that cites
`pa_4Hs8Lm2Qx6Vr9Tc3#FR1`. Instead of searching through old chat logs, he uses
three commands: `diff`, `history`, and `trace`.

## Compare two versions with `diff`

To see what changed between version 2 and version 3 of the spec, Devon runs:

```bash
skopos diff specs/spec-v2.skopos.json specs/spec-v3.skopos.json
```

```text
pa_4Hs8Lm2Qx6Vr9Tc3@2 -> pa_4Hs8Lm2Qx6Vr9Tc3@3
added      FR3  A plan change that leaves too many seats is blocked.
superseded FR1  by FR3
dropped    FR2  Admins get an email after each plan change.
```

Because every item keeps its ID across versions, `skopos diff` compares item by
item. It ignores noise such as reordered items, reordered `refs`, or updated
timestamps. You can also compare a stored JSON file directly with an edited
Markdown file (`skopos diff spec-v2.skopos.json SPEC.md`) before importing.

## Read the whole timeline with `history`

Next, Devon passes every version in the folder to `skopos history`. The order
of the files on the command line does not matter. `skopos` sorts versions into
chains and puts earlier parent artifacts before artifacts that depend on them:

```bash
skopos history specs/*.skopos.json
```

```text
Seat limits (spec pa_4Hs8Lm2Qx6Vr9Tc3)
  version 1  final  2026-11-11  3 items
  version 2  final  2026-11-12  4 items
    added      FR2  Admins get an email after each plan change.
    changed    FR1  status, text (status proposed -> accepted)
    changed    Q1   status (status proposed -> rejected)
  version 3  final  2026-11-13  3 items
    added      FR3  A plan change that leaves too many seats is blocked.
    superseded FR1  by FR3
    dropped    FR2  Admins get an email after each plan change.

In force now
  pa_4Hs8Lm2Qx6Vr9Tc3@3
    G1   No user loses access by surprise when the org changes plan.
    FR3  A plan change that leaves too many seats is blocked.
```

Every item has one of six states:

- `in force`: accepted in the latest version and not superseded.
- `proposed`: still open for decision.
- `rejected`: explicitly rejected and kept in the record.
- `superseded`: replaced by a newer non-rejected item, in the same artifact or
  in another artifact.
- `carried`: carried into another artifact during compaction.
- `dropped`: removed from a later version with no item superseding or carrying
  it.

If a version file is missing (for example, version 2 is absent and only
versions 1 and 3 exist), `skopos history` prints a warning and compares version
3 directly with version 1. Pass `--since 2` to hide older versions, or `--json`
for structured output.

## Answer "why did this change?" with `trace`

Devon wants the full story of `FR1` from that commit message. He runs
`skopos trace`:

```bash
skopos trace pa_4Hs8Lm2Qx6Vr9Tc3#FR1 specs/*.skopos.json
```

```text
pa_4Hs8Lm2Qx6Vr9Tc3#FR1  requirement
now: superseded by pa_4Hs8Lm2Qx6Vr9Tc3@3#FR3 (last in pa_4Hs8Lm2Qx6Vr9Tc3@2)

version 1  added       proposed
    A plan change that leaves too many seats shows a warning.
version 2  changed     status, text (status proposed -> accepted)
    A plan change that leaves too many seats shows a warning with the count.
version 3  superseded  by FR3

pa_4Hs8Lm2Qx6Vr9Tc3@3#FR3 (accepted)
  A plan change that leaves too many seats is blocked.
  detail: A warning was not enough: admins ignored it.
```

In one command, Devon sees the original proposal, when the team accepted it,
when they replaced it, and the exact reason they switched from warnings to
blocking.

In the next chapter, Hannah from the platform team writes a parallel spec, and
Priya merges their work together.
