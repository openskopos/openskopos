# 4. How items connect

A real specification is more than a flat list of requirements. A requirement
exists to serve a goal, a decision resolves an open question, a constraint
mitigates a risk, and a new decision replaces an older one that stopped working.

OpenSkopos captures those relationships with typed items and explicit `refs`.

## The twelve item types

Every item has a type and a matching ID prefix:

| Prefix | Type | When the team uses it |
|---|---|---|
| `G` | `goal` | Why the work exists, in terms people can act on |
| `S` | `success_signal` | How the team verifies that a goal was met |
| `FR` | `requirement` | Behavior or invariant the system must have |
| `ST` | `story` | Concrete user journey that refines a requirement |
| `C` | `constraint` | Hard rule (`always`/`never`), default (`prefer`/`avoid`), or approval gate (`ask_first`) |
| `A` | `assumption` | Fact the team relies on (`unconfirmed`, `confirmed`, or `refuted`) |
| `N` | `non_goal` | Something explicitly out of scope (and whether it is `deferred`) |
| `R` | `risk` | Something that could go wrong, with `likelihood`, `impact`, and `mitigation` |
| `Q` | `open_question` | Unanswered question (with `owner`, `blocking`, `options`, and later `answer`) |
| `D` | `decision` | Choice among options, with `rationale`, `alternatives`, and `consequences` |
| `T` | `term` | Domain word with a `definition`, optional `aliases`, and `code_names` |
| `CR` | `critique` | Review finding with `severity`, `category`, `evidence`, `target`, and `resolution` |

## Linking items with `refs`

During version 2 of the downgrade spec, Priya adds a success signal (`S1`) and
a decision (`D1`) and links them back to the items they relate to:

```yaml
- id: S1
  type: success_signal
  text: Zero support tickets about unexpected lockouts after downgrades for 30 days.
  status: accepted
  verification: Query support tags weekly after launch.
  refs:
    - item: G1
      rel: verifies
- id: D1
  type: decision
  text: Count seats inside the plan-change transaction instead of a nightly job.
  status: accepted
  rationale: Nightly counts can lag by 24 hours and let stale seats slip through.
  alternatives:
    - Trust the nightly seat count.
  refs:
    - item: FR1
      rel: refines
```

To link to an item in another document (such as a term in the billing glossary
or a goal in a separate intent document), include `artifact` and optionally
`version`:

```yaml
refs:
  - item: G1
    artifact: pa_4Hs8Lm2Qx6Vr9Tc3
    version: 2
    rel: derived_from
```

The specification defines ten ref relations: `refines`, `derived_from`,
`depends_on`, `threatens`, `mitigates`, `resolves`, `verifies`, `supersedes`,
`contradicts`, and `relates_to`.

## Replacing a decision with `supersedes`

A month after shipping version 2, Mateo checks the support queue. Admins keep
ignoring the warning banner on plan downgrades (`FR1`). Mateo and Priya decide
to block the downgrade instead of only warning.

When the meaning of an item changes, you never overwrite the old item in place
with a different meaning. Instead, Priya removes `FR1` from version 3, adds a
new item `FR3`, and links it to `FR1` with `supersedes`:

```yaml
- id: FR3
  type: requirement
  text: A plan change that leaves too many seats active is blocked until excess seats are removed.
  status: accepted
  priority: must
  refs:
    - item: FR1
      rel: supersedes
  detail: A warning was not enough: admins ignored it.
```

Because `FR1` is never reused and `FR3` points directly to it, every tool knows
why `FR1` disappeared.

## Citing reference strings in commits, tests, and tickets

Outside the document, Priya cites items with their reference string:

- `pa_4Hs8Lm2Qx6Vr9Tc3#FR3` points to `FR3` in the latest final version.
- `pa_4Hs8Lm2Qx6Vr9Tc3@3#FR3` pins version 3 specifically.

When Priya writes a commit message like `Block downgrade when seats exceed limit (pa_4Hs8Lm2Qx6Vr9Tc3@3#FR3)`,
anyone reading `git blame` a year later can trace that exact ID back to the
requirement, the superseded warning rule, and the rationale behind the change.

Next, Devon joins the team and uses `diff`, `history`, and `trace` to read how
these decisions evolved.
