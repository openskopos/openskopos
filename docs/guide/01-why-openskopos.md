# 1. Why OpenSkopos exists

AI coding agents have made writing code cheap and fast. A single engineer can
ship in an afternoon what used to take a team a week. Yet most teams are
discovering a quiet side effect of that speed: the codebase grows, while the
organization's shared memory shrinks.

When Mateo (product manager) and Priya (software engineer) build a feature with
coding agents, dozens of ad-hoc artifacts pile up along the way. Prompts live
in chat histories nobody opens again. Agent-generated plans sit in temporary
Markdown files with no owner, no status, and no link to the code they produced.
Key trade-offs vanish into pull request threads or closed agent sessions.

Because those ad-hoc docs go stale within days, many teams conclude that
written specs are pointless in an AI coding workflow. That conclusion is a
mistake.

## The cost of organizational amnesia

When teams stop recording decisions cleanly, two expensive problems appear
right away:

- The shared org brain gives itself amnesia. Four months after launch, Devon
  joins the billing team and reads code that blocks plan downgrades. Nobody
  remembers whether a warning banner was tried first, why guest accounts were
  excluded, or who signed off on the rule.
- Coding agents re-learn the same context on every single run. Without a
  durable, structured record of what the team already decided and rejected,
  every new agent session has to rediscover requirements from raw source code,
  guess at intent, and burn tokens reconstructing context that was settled
  months ago. Across the industry, teams are spending billions of tokens asking
  models to infer decisions that should have been written down once.
- Rejected ideas keep coming back. When a bad option disappears from chat
  history or gets deleted from a loose Markdown file, the next agent session or
  new teammate proposes the exact same option again.

Speed without provenance leaves behind code that works today and confuses
everyone tomorrow.

## What OpenSkopos gives a team

OpenSkopos is a plain-text, version-controlled file format (`.skopos.json`,
`.skopos.yaml`, or `.skopos.md`) and a matching toolset for the decisions a
team makes before work is handed over to an AI agent. The file format captures
the team's decisions, and the tools enforce consistency and keep every decision
traceable over time.

Each decision is stored as a typed item: a goal (`G`), requirement (`FR`),
constraint (`C`), assumption (`A`), decision (`D`), risk (`R`), open question
(`Q`), term (`T`), and so on. Software assigns every item a permanent ID like
`FR3` or `D2`, along with attribution (`participants`, `proposed_by`,
`decided_by`) and `evidence` linking back to discussions, quotes, and code.

Combining an artifact ID with an item ID produces a stable reference string:

```text
pa_4Hs8Lm2Qx6Vr9Tc3@2#FR3
```

That address never breaks when someone edits text or reorders sections:

- Priya cites `pa_4Hs8Lm2Qx6Vr9Tc3#FR3` in commit messages, tests, and pull
  requests so every line of generated code keeps clear provenance.
- Mateo leaves rejected options marked `rejected` in the record with their
  rationale, so neither Devon nor an agent wastes time revisiting them.
- When a rule changes later, the team adds a new item that links to the old
  one with `supersedes`, keeping the full chain of reasoning intact.
- An AI agent reads the accepted decisions directly in one compact pass instead
  of burning tokens guessing intent from thousands of lines of code.

## How it fits alongside your existing tools

OpenSkopos lives inside your repository with no server, database, or account
required. Every check, diff, history trace, merge, and compaction runs locally
in the `skopos` CLI, in Rust via `skopos-core`, or in Node and browsers via
WebAssembly (`@openskopos/core`).

If your coding agents already use OpenSpec, Kiro, or GitHub Spec Kit, you keep
your durable decision record in OpenSkopos and export clean accepted specs to
those tools whenever a version is ready.

In the next chapter, Priya installs `skopos` and creates the team's first
intent document.
