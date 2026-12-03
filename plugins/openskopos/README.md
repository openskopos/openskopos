# OpenSkopos plugin

This plugin brings [OpenSkopos](https://openskopos.org) to Claude, ChatGPT
and Codex. OpenSkopos is an open file format for the decisions that a team
makes before an AI agent builds the work: goals, requirements, constraints,
assumptions, risks, open questions and decisions, each with a stable ID such
as `FR2`.

The plugin has two parts:

- The [agent skill](skills/openskopos/SKILL.md). It teaches the model to
  write and change OpenSkopos documents, and to use the `skopos` command line
  tool when it can run commands.
- The public OpenSkopos MCP server at `https://mcp.openskopos.org/mcp`. Its
  tools check and fix a document, convert it between JSON, YAML and Markdown,
  render it, compare versions, trace an item, merge versions, and export a
  document to OpenSpec, Kiro or GitHub Spec Kit. All tools are read-only.

## Install

In Claude Code:

```text
/plugin install openskopos --marketplace openskopos/openskopos
```

[Use OpenSkopos from an agent](https://openskopos.org/docs/mcp/) has the
steps for other agents.

## What it runs and sends

- The skill is text. It may ask the model to run `skopos`, `npx
  @openskopos/cli` or an install script for `skopos` from the
  [install page](https://openskopos.org/docs/install/), and it tells the model
  to ask you before it installs anything.
- The MCP server gets the document text that the model sends in a tool call,
  and sends the result back. It keeps no documents and needs no account. Its
  log has the time, a hashed IP address that changes every day, the client
  name, the tool, sizes and timings, never document text. See the
  [privacy policy](https://openskopos.org/privacy/).

## Free, as is

OpenSkopos is free, non-commercial, open source software under the Apache
License 2.0. The server and the plugin are provided as is, with no warranty,
no support and no uptime promise. See the
[terms](https://openskopos.org/terms/) and [support](https://openskopos.org/support/).

## Package for ChatGPT and Codex

The OpenAI Plugin Directory takes a ZIP of this folder. `plugin.json` and
`mcp.json` are the OpenAI files; `.claude-plugin/plugin.json` and `.mcp.json`
are the Claude files. From the root of the repository:

```bash
(cd plugins/openskopos && zip -r ../../openskopos-plugin.zip . -x '.claude-plugin/*' -x '.mcp.json')
```

Raise `version` in `plugin.json` when you upload a new ZIP. Changes to the
MCP server's tools need no new ZIP: OpenAI scans the server.
