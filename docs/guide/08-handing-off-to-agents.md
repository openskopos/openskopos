# 8. Handing off to coding agents

Once Mateo and Priya finalize the compacted spec, they want two things: a clean
readable view for stakeholders and an unambiguous input for their AI coding
agents.

## Render readable views for humans

`skopos render` formats any document for the terminal or as a self-contained
HTML page with no external scripts or fonts to load:

```bash
# Quick terminal summary with diff markers against version 2
skopos render spec-v3.skopos.json --previous spec-v2.skopos.json

# One standalone HTML page to share in a review or attach to a ticket
skopos render spec-v3.skopos.json --previous spec-v2.skopos.json \
  --html -o spec-v3.html
```

With `--previous`, the view highlights added items, word-level text edits, and
superseded or dropped items. See [Readable views](../render.md) for HTML
fragments and CSS custom properties.

## Export to OpenSpec, Kiro, or GitHub Spec Kit

Priya's coding agents work inside an OpenSpec workflow, while another team at
the company uses Kiro and Spec Kit. Rather than rewriting the spec by hand,
Priya exports directly from OpenSkopos:

```bash
skopos export spec-v3.skopos.json --to openspec --name seat-limits
skopos export spec-v3.skopos.json --to kiro --name seat-limits
skopos export spec-v3.skopos.json --to speckit -o ../billing
```

Every exporter follows the same safety rules:

- Only `accepted` items are exported. Proposed and rejected items are never
  handed to an agent as requirements to build.
- Every exported line ends with its reference string (for example
  `` `pa_4Hs8Lm2Qx6Vr9Tc3@3#FR3` ``) so reviewers can trace generated code back
  to the exact decision.
- Items that were skipped (proposed, rejected, or types the target tool lacks)
  are listed in a "Not exported" section so nothing disappears silently.

See [Exporters](../exporters.md) for the exact file mapping of each tool.

## Give agents the skill and MCP server

When Priya wants an AI coding agent to read, update, check, and version
OpenSkopos documents directly during a session, she has two complementary
options:

- Agent skill: install [SKILL.md](../skill.md) into Claude Code, Codex, Amp,
  Cursor, or another agent so it knows how to record decisions, run `skopos
  check`, and avoid inventing item IDs.
- Hosted MCP server: for agents that cannot run local shell commands, connect
  to `https://mcp.openskopos.org/mcp` (Streamable HTTP, no account needed). It
  runs the same `skopos-core` reference implementation to check, fix, convert,
  diff, render, and merge documents. See [Use OpenSkopos from an agent](../mcp.md).

In the next chapter, Priya wires `skopos` into CI so broken specs, missing IDs,
and open conflicts are caught automatically on every pull request.
