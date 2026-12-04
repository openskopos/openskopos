# Agent skill

This skill teaches an AI coding agent to record decisions in the OpenSkopos
format. It shows the agent how to read and change items by ID with the `skopos`
tool, check and fix documents, write new specs, make new versions, search and
compact the history, and merge several documents into one.

The skill follows the [Agent Skills](https://agentskills.io) format, so it works
in Claude Code, Codex, Amp, Cursor, GitHub Copilot, Gemini CLI and other agents
that read skills. `SKILL.md` stays short so it uses less context on routine
tasks, and four files under `references/` hold the detailed guides that an agent
loads only when needed.

[Download the skill archive (openskopos.tar.gz)](../plugins/openskopos/skills/openskopos)

## Install

The [skills CLI](https://github.com/vercel-labs/skills) installs the skill
folder (both `SKILL.md` and `references/`) for the agents it finds on your
computer:

```bash
npx skills add openskopos/openskopos
```

Or unpack the archive into the skills folder of your agent:

| Agent | In a project | For all your projects |
|---|---|---|
| Claude Code | `.claude/skills/openskopos/` | `~/.claude/skills/openskopos/` |
| Codex, Amp, Cursor, GitHub Copilot, Gemini CLI | `.agents/skills/openskopos/` | `~/.agents/skills/openskopos/` |

For example, to add it to a project for Codex, Amp and the other agents in
the second row:

```bash
mkdir -p .agents/skills
curl -sSLf https://openskopos.org/skills/openskopos.tar.gz | tar -xz -C .agents/skills
```

Commit the folder, so everyone who works in the project gets the skill. The
agent uses the [skopos tool](install.md) if it is installed, and otherwise
`npx @openskopos/cli` or the [browser tools](https://openskopos.org/tools/).

In Claude Code, you can install the skill and the MCP server together as a
plugin:

```text
/plugin marketplace add openskopos/openskopos
/plugin install openskopos@openskopos
```

The plugin has no fixed version: each commit to this repository is a new
version. Claude Code updates plugins from other marketplaces only when you
ask, so turn on auto-update for the `openskopos` marketplace under
`/plugin` > Marketplaces, or update by hand:

```bash
claude plugin marketplace update openskopos
claude plugin update openskopos@openskopos
```

To give a whole team the plugin with auto-update, commit this to
`.claude/settings.json` in the project:

```json
{
  "extraKnownMarketplaces": {
    "openskopos": {
      "source": { "source": "github", "repo": "openskopos/openskopos" },
      "autoUpdate": true
    }
  },
  "enabledPlugins": { "openskopos@openskopos": true }
}
```

The MCP server is remote, so it is always the newest version. Only the skill
text comes from the installed copy.

## MCP server

If your agent cannot install the `skopos` tool or run a shell, connect it to
the OpenSkopos MCP server. The skill tells the agent when to use it. It needs
no account and stores no documents. Each IP can make 30 tool calls a minute
and 1,000 a day, and a document can have up to 500 items.

```bash
claude mcp add --transport http openskopos https://mcp.openskopos.org/mcp
```

[mcp.openskopos.org](https://mcp.openskopos.org/) has the commands for
Codex, Amp, Cursor, VS Code and Claude.

## The skill

Reference guides bundled under `references/`:

- [install.md](../plugins/openskopos/skills/openskopos/references/install.md): installing `skopos` on macOS, Linux and Windows.
- [authoring.md](../plugins/openskopos/skills/openskopos/references/authoring.md): file kinds, item types, fields, refs, evidence and authoring new Markdown documents.
- [versions-and-merge.md](../plugins/openskopos/skills/openskopos/references/versions-and-merge.md): versions, Markdown import, history, merging, conflicts and compaction.
- [integrations.md](../plugins/openskopos/skills/openskopos/references/integrations.md): exports to OpenSpec/Kiro/Spec Kit, MCP server and browser tools.

The text of [SKILL.md](../plugins/openskopos/skills/openskopos/SKILL.md):
