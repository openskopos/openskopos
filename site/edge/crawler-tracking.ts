// Bunny Edge Script (middleware) for the openskopos.org pull zone. It does
// three things:
//
// - It reports requests from AI assistants, search engines and training
//   crawlers to DataFast, which shows them in the Bot traffic card. Crawlers
//   do not run the browser script on the pages, so this runs on the CDN.
// - It serves the Markdown copy of a page (site/build.sh writes /guide.md for
//   /guide/) when a request to the page asks for text/markdown, and keeps
//   each copy out of search results.
// - It makes GitHub's redirects, such as /guide to /guide/, go to https.
//
// The pull zone needs "Run script before cache" turned on. Without it the
// client hooks below never run. site/edge/README.md has the whole setup.

import * as BunnySDK from "npm:@bunny.net/edgescript-sdk@0.13.0";
import { trackAICrawlerResponse } from "npm:@datafast/ai-crawl@1.0.9";

const site = "https://openskopos.org";

const config = {
  // The public website ID, the same one as in the script tag on each page.
  websiteId: "dfid_1r4Qm5UNUqHW9qbB0ZomE",
  domain: "openskopos.org",
  publicOrigin: site,
  // The Bot traffic token (dfbot_...), from a secret of the script in Bunny.
  // Never put it in this file. Without it, DataFast accepts the requests until
  // "Reject unauthenticated requests" is turned on.
  authToken: Deno.env.get("DATAFAST_BOT_TOKEN"),
  // Bunny replaces any X-Real-IP that the visitor sends. The package would
  // first read headers such as CF-Connecting-IP, which a visitor can set.
  getIp: (request: Request) => request.headers.get("x-real-ip"),
};

declare const Bunny: { v1: { waitUntil(promise: Promise<unknown>): void } };

// The parts of the site whose pages have a Markdown copy. Keep this in step
// with the pages in site/build.sh.
const sections = /^\/(guide|docs|spec|changelog|support|privacy|terms)(\/|\.md$)/;

// The Markdown copy of a page URL: /guide.md for /guide/, /index.md for /.
function copyOf(path: string): string | null {
  if (path === "/") return "/index.md";
  if (path.endsWith("/") && sections.test(path)) return path.slice(0, -1) + ".md";
  return null;
}

// The page URL of a Markdown copy: /guide/ for /guide.md and for
// /guide/index.md, the URL that the site used before.
function pageOf(path: string): string | null {
  if (path === "/index.md") return "/";
  if (!sections.test(path)) return null;
  if (path.endsWith("/index.md")) return path.slice(0, -"index.md".length);
  if (path.endsWith(".md")) return path.slice(0, -".md".length) + "/";
  return null;
}

// The weight that an Accept header gives a media type. The most specific
// range that matches wins (RFC 9110, section 12.5.1). 0 if none matches.
function quality(accept: string, type: string): number {
  let specificity = -1;
  let weight = 0;
  for (const part of accept.toLowerCase().split(",")) {
    const [range, ...params] = part.split(";").map((s) => s.trim());
    const s = range === type ? 2 : range === type.split("/")[0] + "/*" ? 1 : range === "*/*" ? 0 : -1;
    if (s <= specificity) continue;
    specificity = s;
    const q = params.find((p) => p.startsWith("q="));
    weight = q ? Number(q.slice(2)) || 0 : 1;
  }
  return weight;
}

// True if the client names text/markdown and likes it at least as much as
// HTML. Claude Code sends "text/markdown, text/html, */*", with equal weights.
// A browser never names text/markdown, and */* alone does not count.
function wantsMarkdown(accept: string): boolean {
  if (!/(^|,)\s*text\/markdown\s*(;|,|$)/i.test(accept)) return false;
  const markdown = quality(accept, "text/markdown");
  return markdown > 0 && markdown >= quality(accept, "text/html");
}

// The page that the client asked for, on a request that this script changed
// to the page's Markdown copy.
const askedFor = "x-openskopos-page";

BunnySDK.net.http
  // The URL is used only by local runs. On Bunny, the pull zone's origin is used.
  .servePullZone({ url: site })
  .onClientRequest(async (ctx) => {
    // Runs before the cache. The request goes on with the URL of the copy,
    // so the cache keeps the copy under its own URL, apart from the HTML.
    const url = new URL(ctx.request.url);
    const copy = copyOf(url.pathname);
    const accept = ctx.request.headers.get("accept") ?? "";
    if (!copy || !["GET", "HEAD"].includes(ctx.request.method) || !wantsMarkdown(accept)) {
      return ctx.request;
    }
    const page = url.pathname;
    url.pathname = copy;
    const request = new Request(url, ctx.request);
    request.headers.set(askedFor, page);
    return request;
  })
  .onClientResponse(async (ctx) => {
    const url = new URL(ctx.request.url);
    const page = ctx.request.headers.get(askedFor) ?? url.pathname;
    const headers = new Headers(ctx.response.headers);

    if (copyOf(page)) {
      // A page URL answers with HTML or Markdown, depending on Accept.
      headers.append("vary", "Accept");
    }
    if ((headers.get("content-type") ?? "").startsWith("text/markdown")) {
      const canonical = copyOf(page) ? page : pageOf(url.pathname);
      if (canonical) {
        headers.set("link", `<${site}${canonical}>; rel="canonical"`);
      }
      // A copy at its own URL, such as /guide.md, stays out of search results,
      // so it never competes with its page. Markdown at the page URL itself
      // gets no noindex: that would tell a search engine to drop the page.
      if (canonical && !copyOf(page)) {
        headers.set("x-robots-tag", "noindex");
      }
    }

    // GitHub Pages redirects to http, such as /guide to
    // http://openskopos.org/guide/, because Bunny fetches from it over http.
    const location = headers.get("location");
    if (location) {
      headers.set("location", location.replace(/^http:\/\/(www\.)?openskopos\.org(?=\/|$)/, site));
    }

    const response = new Response(ctx.response.body, {
      status: ctx.response.status,
      statusText: ctx.response.statusText,
      headers,
    });

    // The package skips people and static files, and sends crawler requests in
    // the background, so the response never waits for DataFast. It reports the
    // page that the crawler asked for, also when it got the Markdown copy.
    const request = page === url.pathname ? ctx.request : new Request(new URL(page, url), ctx.request);
    trackAICrawlerResponse(request, response, {
      waitUntil: (promise) => Bunny.v1.waitUntil(promise),
    }, config);
    return response;
  });
