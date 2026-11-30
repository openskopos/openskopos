# 9. Running skopos in CI

Once Mateo, Priya, Hannah, and coding agents are all editing OpenSkopos files
in pull requests, manual checks stop scaling. Someone edits a YAML file by hand
and forgets an ID, an agent leaves an unresolved conflict in a merged draft, or
a formatting tweak produces noisy diffs.

Priya adds a small CI workflow so every pull request checks the whole
`decisions/` folder in one command.

## One command with composable flags

`skopos check` accepts files or folders (walking folders recursively for
`*.skopos.json`, `*.skopos.yaml`, and `*.skopos.yml` while skipping `.git`,
`node_modules`, and `target`). By default it checks the JSON Schema and the
rules in section 9 of the specification. Add any combination of flags, or pass
`--all` to turn all of them on at once:

| Flag | Catches |
|---|---|
| *(default)* | Invalid JSON/YAML/Markdown, schema errors, duplicate item IDs, low counters, or broken `previous_version` links |
| `--fmt` | Files not written in canonical key order and layout |
| `--ids` | Missing document, participant, or item IDs, unresolved participant names, or counters below the highest ID |
| `--conflicts` | Unresolved merge or term conflicts (`proposed` pairs linked with `contradicts`) |
| `--all` | Enables `--fmt`, `--ids`, and `--conflicts` together |

For CI, Priya runs one command on the whole folder:

```bash
skopos check --all decisions/
```

Locally, Priya can also combine `--fix` with `--all` (or `--fmt --ids`) to
assign missing IDs, repair auto-fixable schema issues, and format every file in
one pass:

```bash
skopos check --all --fix decisions/
```

Any problem that requires a human choice (such as an open conflict or a
constraint missing its `modality`) stays in the output with exit code 1. You
can still run `skopos fmt --check decisions/`, `skopos ids --check decisions/`,
or `skopos conflicts decisions/` individually when you only want one check.

## A GitHub Actions workflow

Installing the prebuilt binary in CI takes a few seconds and needs no Rust
toolchain. You can also run `npx @openskopos/cli` if your CI runner already has
Node 20 or later.

Here is the workflow Priya commits to `.github/workflows/skopos.yml`:

```yaml
name: OpenSkopos checks

on:
  pull_request:
    paths:
      - "decisions/**"

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install skopos
        run: |
          curl --proto '=https' --tlsv1.2 -LsSf \
            https://github.com/openskopos/openskopos/releases/latest/download/skopos-installer.sh | sh
          echo "$HOME/.cargo/bin" >> "$GITHUB_PATH"

      - name: Validate documents
        run: skopos check --all decisions/
```

If you prefer Node with no installer step, replace the install step with
`actions/setup-node@v4` (Node 20 or later) and run `npx @openskopos/cli check
--all decisions/`.

## Pinning a version in CI

The workflow above installs the latest release. When Priya wants reproducible
CI builds that only upgrade when the team decides, she pins a release tag in
the installer URL or npm package name:

```bash
# Release installer pinned to 0.3.0
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/openskopos/openskopos/releases/download/v0.3.0/skopos-installer.sh | sh

# Or npm pinned to 0.3.0
npx @openskopos/cli@0.3.0 check --all decisions/
```

## Review helpers in pull requests

Beyond pass/fail checks, CI can make spec pull requests faster for Mateo and
Hannah to review:

- Diff summary: run `skopos diff old.skopos.json new.skopos.json` to print
  added, changed, superseded, and dropped items by ID in the job summary.
- Rendered HTML preview: run `skopos render new.skopos.json --previous
  old.skopos.json --html -o preview.html` and upload `preview.html` as a
  workflow artifact so reviewers can read word-level diffs in their browser.
- Export dry run: run `skopos export spec.skopos.json --to openspec --dry-run`
  to confirm accepted items export cleanly and catch stray `proposed` items
  before handing the spec to coding agents.

## Pre-commit checks locally

To catch mistakes before pushing, Priya adds a two-line pre-commit hook that
checks staged `.skopos.json` and `.skopos.yaml` files:

```bash
staged=$(git diff --cached --name-only --diff-filter=ACM -- '*.skopos.json' '*.skopos.yaml')
[ -z "$staged" ] || skopos check --all $staged
```

In the final chapter, Priya and Devon integrate `skopos-core` and
`@openskopos/core` directly into custom Rust and TypeScript tools.
