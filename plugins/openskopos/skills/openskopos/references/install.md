# Install the `skopos` command line tool

Run `skopos --version`. If it prints a version, use it. If not, pick the first
way that fits the machine (check with `uname -sm`, `brew --version`,
`cargo --version` or `node --version`), tell the user what you will install,
and ask before you install it. If you cannot install anything, see
`references/integrations.md`.

1. macOS or Linux with Homebrew: `brew install openskopos/tap/skopos`
2. macOS or Linux: the install script. It puts `skopos` in `~/.cargo/bin`.
   If that folder is not on `PATH`, run `~/.cargo/bin/skopos`.

   ```bash
   curl --proto '=https' --tlsv1.2 -LsSf https://github.com/openskopos/openskopos/releases/latest/download/skopos-installer.sh | sh
   ```

3. Windows: the install script, in PowerShell.

   ```powershell
   powershell -ExecutionPolicy Bypass -c "irm https://github.com/openskopos/openskopos/releases/latest/download/skopos-installer.ps1 | iex"
   ```

4. A Rust toolchain: `cargo install --locked skopos`
5. Node 20 or later: `npm install --global @openskopos/cli`, or use
   `npx @openskopos/cli` in place of `skopos` with nothing installed, for
   example `npx @openskopos/cli check intent.skopos.yaml`. It has the same
   commands and output.

If scripts and package managers are not allowed, download the archive for
the platform from
`https://github.com/openskopos/openskopos/releases/latest/download/<archive>`,
check it against `<archive>.sha256`, and extract it. A `.tar.xz` has the
binary in a folder, such as `skopos-x86_64-unknown-linux-gnu/skopos`. The
`.zip` has `skopos.exe`.

| Platform | Archive |
|---|---|
| macOS, Apple silicon | `skopos-aarch64-apple-darwin.tar.xz` |
| macOS, Intel | `skopos-x86_64-apple-darwin.tar.xz` |
| Linux, x86-64 | `skopos-x86_64-unknown-linux-gnu.tar.xz` |
| Linux, x86-64, static (musl) | `skopos-x86_64-unknown-linux-musl.tar.xz` |
| Linux, ARM64 | `skopos-aarch64-unknown-linux-gnu.tar.xz` |
| Windows, x86-64 | `skopos-x86_64-pc-windows-msvc.zip` |

More: https://openskopos.org/docs/install.md
