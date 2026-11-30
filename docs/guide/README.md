# The OpenSkopos Guide

This guide walks through OpenSkopos from start to finish. You will follow one
small product team as they decide on a feature, write and edit specs, track
changes across versions, merge parallel work, compact old history, and hand off
specs to coding agents.

## Meet the team

Every example in this guide follows the same billing team at a fictional SaaS
company building self-serve plan downgrades:

- Priya, senior software engineer. She maintains the billing service, runs
  `skopos` in the terminal, and hands accepted specs to coding agents.
- Mateo, product manager. He writes goals, requirements, and open questions in
  Markdown and reviews diffs before signing off.
- Hannah, staff engineer on the platform team. She works in parallel on seat
  accounting rules and merges her work with Priya's.
- Devon, a new engineer who joins the team four months later and needs to learn
  why the billing rules work the way they do.

## Chapters

1. [Why OpenSkopos exists](01-why-openskopos.md): why team decisions drift out
   of sync and what stable item IDs give people and agents.
2. [Install and first document](02-install-and-first-document.md): install
   `skopos`, write your first intent document, and validate it with `check` and
   `ids`.
3. [Editing in Markdown](03-editing-in-markdown.md): convert documents to
   Markdown for editing, use generous reading, and save new versions with
   `import`.
4. [How items connect](04-how-items-connect.md): use the twelve item types,
   link items with `refs` and `supersedes`, and cite reference strings in
   commits and tickets.
5. [Tracking history](05-tracking-history.md): compare versions with `diff`,
   read full timelines with `history`, and answer "why" questions with `trace`.
6. [Working in parallel](06-working-in-parallel.md): combine two drafts with
   `merge`, resolve `conflicts`, and share terms in a glossary.
7. [Keeping an area clean](07-keeping-an-area-clean.md): fold accumulated
   versions and parallel files with `compact`, keep history accurate across
   compactions, and search archives.
8. [Handing off to coding agents](08-handing-off-to-agents.md): render views for
   review, export to OpenSpec, Kiro, and Spec Kit, and connect agents via the
   agent skill and MCP server.
9. [Running skopos in CI](09-running-in-ci.md): enforce validation, formatting,
   IDs, and conflict checks in GitHub Actions and pre-commit hooks.
10. [Using the libraries](10-using-the-libraries.md): call `skopos-core` from
   Rust and `@openskopos/core` from JavaScript, TypeScript, and browsers.

If you already know the basics and want a quick lookup, jump to the
[CLI reference](../../crates/skopos/README.md) or the
[OpenSkopos 0.3 specification](../../spec/0.3/README.md).
