// Reports unexpected errors to a Sentry-compatible endpoint, when SENTRY_DSN
// is set. It is off when SENTRY_DSN is not set.
//
// A report has the kind of error, the stack frames (file, function, line),
// the release, the environment, and the request method and path. It never has
// the error message, the request body, the query or the headers: an error
// message can quote the document, and headers can hold tokens.
//
// A report never waits and never throws: the request goes out in the
// background, and a failure is ignored.

/** The store endpoint and key of a DSN such as https://key@host/1, or null. */
export function parseDsn(dsn) {
  try {
    const url = new URL(dsn);
    const project = url.pathname.split("/").filter(Boolean);
    const id = project.pop();
    if (!url.username || !id) return null;
    const prefix = project.length ? `/${project.join("/")}` : "";
    return { endpoint: `${url.protocol}//${url.host}${prefix}/api/${id}/store/`, key: decodeURIComponent(url.username) };
  } catch {
    return null;
  }
}

/** The frames of a V8 stack, oldest first, without the message line. */
export function frames(stack) {
  const out = [];
  for (const line of String(stack ?? "").split("\n")) {
    const m = /^\s*at (?:(.+?) \()?(.+?):(\d+):(\d+)\)?$/.exec(line);
    if (!m) continue;
    out.push({ function: m[1] || "?", filename: m[2], lineno: Number(m[3]), colno: Number(m[4]), in_app: !m[2].startsWith("node:") });
  }
  return out.reverse();
}

/**
 * Makes `report(error, { request, tool })`. Gives a function that does
 * nothing when `env.SENTRY_DSN` is not set or is not a valid DSN.
 */
export function reporter({ env = {}, release, fetch = globalThis.fetch } = {}) {
  const dsn = env.SENTRY_DSN ? parseDsn(env.SENTRY_DSN) : null;
  if (!dsn) return () => {};
  const environment = env.SENTRY_ENVIRONMENT || "production";
  return (error, { request, tool } = {}) => {
    try {
      const type = (error && typeof error === "object" && error.name) || typeof error;
      const stack = error && typeof error === "object" ? frames(error.stack) : [];
      const event = {
        event_id: crypto.randomUUID().replaceAll("-", ""),
        timestamp: Date.now() / 1000,
        platform: "javascript",
        level: "error",
        release,
        environment,
        exception: {
          values: [{ type: String(type).slice(0, 100), ...(stack.length ? { stacktrace: { frames: stack } } : {}), mechanism: { type: "generic", handled: false } }],
        },
      };
      if (request) {
        const url = new URL(request.url);
        event.request = { method: request.method, url: `${url.origin}${url.pathname}` };
        event.transaction = tool ? `tools/call ${tool}` : `${request.method} ${url.pathname}`;
      }
      if (tool) event.tags = { tool: String(tool).slice(0, 100) };
      const auth = `Sentry sentry_version=7, sentry_client=openskopos-mcp/${release}, sentry_key=${dsn.key}`;
      Promise.resolve()
        .then(() => fetch(dsn.endpoint, {
          method: "POST",
          headers: { "content-type": "application/json", "x-sentry-auth": auth },
          body: JSON.stringify(event),
        }))
        .then((res) => res?.body?.cancel?.())
        .catch(() => {});
    } catch {
      // Reporting must never break a request.
    }
  };
}
