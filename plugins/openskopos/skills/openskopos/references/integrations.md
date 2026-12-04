# Exports, MCP server and browser tools

## Give the decisions to an agent or a tool

```bash
skopos convert --to md spec.skopos.json --input glossary.skopos.json -o SPEC.md
skopos export spec.skopos.json --to openspec    # or kiro, speckit
skopos render spec.skopos.json                  # text; --html -o spec.html for a page
```

`--input` copies the accepted terms of pinned glossaries, the accepted rules of
pinned `agent_rules` artifacts and the items that refs point to into the
Markdown file. `export` writes only accepted items, and lists the others. Use
`--dry-run` to see the files first. It does not overwrite files without
`--force`.

## Without the command line tool

Use the CLI when you can: it works on files on disk and has no limits. If you
cannot install it or run a shell, use the OpenSkopos MCP server or the browser
tools.

### MCP server

`https://mcp.openskopos.org/mcp` is a remote MCP server (Streamable HTTP). It
needs no account and stores no documents. If its tools are not in your tool
list, give the user the command for their agent:

```bash
claude mcp add --transport http openskopos https://mcp.openskopos.org/mcp   # Claude Code
codex mcp add openskopos --url https://mcp.openskopos.org/mcp               # Codex
amp mcp add openskopos https://mcp.openskopos.org/mcp                       # Amp
```

Other agents: https://mcp.openskopos.org/

Its tools are `check`, `fix`, `convert`, `assign_ids`, `render`, `diff`,
`history`, `trace`, `merge`, `conflicts`, `resolve`, `export` and `spec`. They
do the work of the CLI commands with the same names (`assign_ids` is
`skopos ids`, `fix` is `skopos check --fix`). `spec` returns the
specification and has no CLI command. You pass each document as text
(JSON, YAML or Markdown), and the tool returns the result as text. Write the
result to the file yourself.

Limits: 1 MB per request, 500 items per document (200 for `merge`), 20
documents for `history` and `trace`, and per IP 30 tool calls a minute and
1,000 a day. When a call fails because of a limit, tell the user and use the
CLI.

### Browser tools

https://openskopos.org/tools/ runs the same checks in the browser:
Validate (check, see problems, convert), Author (write a document), Compare,
History, Merge (two drafts and their conflicts) and Agent file (one Markdown
file for an agent, or an export). The JSON Schema is at
https://openskopos.org/schema/artifact/0.3.json for editors.
