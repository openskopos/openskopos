# Documentation

These pages tell you how to use OpenSkopos documents and the tools of the
reference implementation. The [specification](../spec/0.2/README.md) defines
the format.

## Start here

- [The OpenSkopos Guide](guide/README.md): step-by-step book from why
  OpenSkopos exists through editing, history, merging, compaction, and agents.
- [Install the skopos tool](install.md) on macOS, Linux or Windows.
- [Use OpenSkopos from an agent](mcp.md): connect Claude Code, Codex,
  Cursor or another agent to the OpenSkopos MCP server.
- [Changelog](../RELEASES.md): what each release added, changed and removed.
- [Editor support](editors.md): get validation and completion for your
  documents in your editor.
- [Agent skill](skill.md): teach your AI coding agent to record decisions in
  the OpenSkopos format.

## Tools

- [The skopos command line tool](../crates/skopos/README.md): all commands
  and their options.
- [Compaction](compaction.md): fold versions and parallel documents into clean
  current drafts while keeping old decisions traceable and searchable.
- [Readable views](render.md): show a document as text in the terminal or
  as an HTML page.
- [Exporters](exporters.md): write a document as an OpenSpec, Kiro or Spec Kit
  spec.
- [The @openskopos/cli npm package](../npm/cli/README.md): the same tool for
  Node.

## Libraries

- [skopos-core](../crates/skopos-core/README.md), for Rust.
- [@openskopos/core](../npm/core/README.md), for JavaScript and TypeScript in
  Node and in browsers.

## The format

- [Specification 0.3](../spec/0.3/README.md)
- [Specification 0.2](../spec/0.2/README.md)
- [Changelog of the format](../spec/CHANGELOG.md)
- [JSON Schema 0.3](../schema/artifact/0.3.json)
- [JSON Schema 0.2](../schema/artifact/0.2.json)
- [Conformance cases](../conformance/README.md): the documents that all
  implementations must accept or reject.
