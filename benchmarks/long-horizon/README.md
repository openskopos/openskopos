# Long-horizon agent benchmark: decision records

This folder holds the exact starting decision records, shared team documents, base code, and ticket prompts given to each of the four setups in the [long-horizon agent benchmark](../../docs/research/long-horizon-agent-benchmark.md).

All four setups were generated from the same six-month simulated project history (190 events across 12 two-week sprints covering 102 policy topics). Every setup started from the same base Python codebase and the same 42 older team documents, and ran the same 19 sequential tickets.

## Contents

- [`os/`](os/): OpenSkopos setup. Compacted current state (`decisions/spec-v12.skopos.json` and `decisions/glossary-v1.skopos.json`), compressed history archive (`decisions/archive.skopos.jsonl.zst`), and `CLAUDE.md`.
- [`doc/`](doc/): Living doc (ideal) setup. A single `DESIGN.md` (604 lines) kept 100% up to date with every meeting, chat, and ticket decision, plus `CLAUDE.md`.
- [`threads/`](threads/): Threads only setup. Raw exports in `notes/` (21 meeting notes, 12 `#billing` chat exports, and 33 ticket threads), plus `CLAUDE.md`.
- [`docthreads/`](docthreads/): Doc + threads setup. A `DESIGN.md` (499 lines) updated after billing sync meetings only, plus `CLAUDE.md`. During the benchmark, this setup also received the same `notes/` folder as `threads/`.
- [`shared/`](shared/): Shared starting state given to all four setups: the 42 older team documents in `docs/`, the lagging base Python package in `billing/`, and the 19 ticket prompts in [`TICKETS.md`](shared/TICKETS.md).
