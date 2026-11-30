# 10. Using the libraries

Everything the `skopos` CLI does lives in one pure Rust library, `skopos-core`.
It performs no file or network I/O and compiles to `wasm32-unknown-unknown`, so
the Rust crate, the CLI, the npm package `@openskopos/core`, the browser tools,
and the MCP server all produce the same results.

## Rust (`skopos-core`)

Priya builds an internal CI check in Rust that validates every spec, inspects
its history, and searches current documents alongside archived `.jsonl.zst`
files:

```rust
use std::collections::BTreeMap;
use skopos_core::{check, parse, Format};
use skopos_core::compact::{compact, Options};
use skopos_core::history::history;
use skopos_core::search::search_all;

let doc = parse(&json_text, Format::Json)?;
let problems = check(&doc);
assert!(problems.is_empty());

let h = history(&all_versions);
let fr1 = h.find("pa_4Hs8Lm2Qx6Vr9Tc3#FR1")?;
println!("{}", h.trace_text(fr1));

let compacted = compact(
    &area_docs,
    &Options {
        now: Some("2026-11-29T09:00:00Z".into()),
        context: &other_area_docs,
        titles: BTreeMap::from([("spec".into(), "Billing specification".into())]),
    },
    &mut || generate_artifact_id(),
)?;

let found = search_all(&current_docs, [archive_bytes.as_slice()], "seat")?;
```

See the [Rust library reference](../../crates/skopos-core/README.md) for every
module (`check`, `fix`, `diff`, `history`, `merge`, `compact`, `search`,
`markdown`, `render`, `export`, and `model`).

## JavaScript, TypeScript, and browsers (`@openskopos/core`)

Devon builds a small internal spec browser in TypeScript. In Node 20 or later,
the WebAssembly module loads automatically when you import it. In a browser,
call `await init()` once before calling other functions:

```js
import {
  check,
  compact,
  history,
  merge,
  parse,
  renderHtml,
  search,
} from "@openskopos/core";

const v1 = parse(v1Text, "yaml");
const v2 = parse(v2Text, "yaml");

if (check(v2).length === 0) {
  const html = renderHtml(v2, { previous: v1, fragment: true });
  const timeline = history([v1, v2]);
  const compacted = compact([v1, v2], {
    context: otherAreaDocs,
    titles: { spec: "Billing specification" },
  });
  const hits = search([v2], [archiveBytes], "seat");
}
```

Every document passes in and out as a plain object matching `JSON.parse`, with
TypeScript definitions included. See the
[`@openskopos/core` reference](../../npm/core/README.md) for the complete API.

## Where to go next

- Browse the [CLI command reference](../../crates/skopos/README.md) for every
  flag and exit code.
- Read the [OpenSkopos 0.3 specification](../../spec/0.3/README.md) if you are
  building your own tool.
- Try the [browser tools](/tools/) to check, convert, compare, and merge
  documents right in your browser.
