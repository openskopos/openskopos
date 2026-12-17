import { test, afterEach } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as sk from "@openskopos/core";
import { createHandler } from "../src/server.js";
import { parseDsn } from "../src/report.js";

const root = new URL("../../", import.meta.url);
const specText = readFileSync(new URL("spec/0.3/README.md", root), "utf8");
const valid = readFileSync(new URL("conformance/valid/spec-all-types-v3.json", root), "utf8");

// A core whose check fails with a message that quotes the document.
const broken = { ...sk, check: (doc) => { if (doc && Object.keys(doc).length) throw new TypeError(`bad ${JSON.stringify(doc).slice(0, 40)}`); return sk.check(doc); } };

const realFetch = globalThis.fetch;
afterEach(() => { globalThis.fetch = realFetch; });

function stubFetch() {
  const sent = [];
  globalThis.fetch = async (url, init) => { sent.push({ url: String(url), init }); return new Response("{}"); };
  return sent;
}

const settle = () => new Promise((r) => setTimeout(r, 10));

async function crash(env) {
  const handle = createHandler({ sk: broken, specText, env: () => env, log: () => {} });
  const res = await handle(new Request("https://mcp.example/mcp?secret=1", {
    method: "POST",
    headers: { "content-type": "application/json", authorization: "Bearer token-123" },
    body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "check", arguments: { document: valid } } }),
  }));
  const json = await res.json();
  assert.equal(json.result.isError, true);
  await settle();
}

test("parses a DSN into the store endpoint and key", () => {
  assert.deepEqual(parseDsn("https://abc@errors.example/42"), { endpoint: "https://errors.example/api/42/store/", key: "abc" });
  assert.deepEqual(parseDsn("http://abc@localhost:9000/sub/7"), { endpoint: "http://localhost:9000/sub/api/7/store/", key: "abc" });
  assert.equal(parseDsn("not a dsn"), null);
  assert.equal(parseDsn("https://errors.example/42"), null);
});

test("an internal error sends one event to the DSN, without the message, body, query or headers", async () => {
  const sent = stubFetch();
  await crash({ SENTRY_DSN: "https://abc@errors.example/42", SENTRY_ENVIRONMENT: "test" });

  assert.equal(sent.length, 1);
  const [{ url, init }] = sent;
  assert.equal(url, "https://errors.example/api/42/store/");
  assert.equal(init.method, "POST");
  assert.match(init.headers["x-sentry-auth"], /sentry_key=abc/);

  const event = JSON.parse(init.body);
  assert.match(event.event_id, /^[0-9a-f]{32}$/);
  assert.equal(event.level, "error");
  assert.equal(event.release, `openskopos-mcp@${sk.version()}`);
  assert.equal(event.environment, "test");
  assert.deepEqual(event.request, { method: "POST", url: "https://mcp.example/mcp" });
  assert.equal(event.tags.tool, "check");
  const [exception] = event.exception.values;
  assert.equal(exception.type, "TypeError");
  assert.equal(exception.value, undefined);
  assert.ok(exception.stacktrace.frames.length > 0);
  assert.ok(exception.stacktrace.frames.every((f) => f.filename && f.lineno > 0));

  for (const secret of ["bad ", "secret", "token-123", "Bearer"]) {
    assert.ok(!init.body.includes(secret), `the event has ${secret}`);
  }
});

test("an error that nothing catches is reported, then thrown as before", async () => {
  const sent = stubFetch();
  const handle = createHandler({ sk, specText, env: () => ({ SENTRY_DSN: "https://abc@errors.example/42" }), log: () => {} });
  const request = { url: "https://mcp.example/mcp", method: "POST", headers: { get() { throw new RangeError("boom"); } } };
  await assert.rejects(handle(request), RangeError);
  await settle();
  assert.equal(sent.length, 1);
  assert.equal(JSON.parse(sent[0].init.body).exception.values[0].type, "RangeError");
});

test("sends nothing when SENTRY_DSN is not set, and a failed report does not break the request", async () => {
  const sent = stubFetch();
  await crash({});
  assert.equal(sent.length, 0);

  globalThis.fetch = () => { throw new Error("network down"); };
  await crash({ SENTRY_DSN: "https://abc@errors.example/42" });
  globalThis.fetch = async () => { throw new Error("network down"); };
  await crash({ SENTRY_DSN: "https://abc@errors.example/42" });
});
