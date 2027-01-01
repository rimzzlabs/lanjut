/**
 * The only server code Lanjut runs. Every page is a static file; this Worker
 * sits in front of a few paths to relay feedback from the site and from the
 * desktop app (and email the maintainer about it) and find similar issues,
 * serve the contributor list and the star count,
 * pick the visitor's language, forward addresses from older layouts, answer
 * an agent that asks for Markdown with the page's Markdown copy, and
 * serve the workspace page for /workspace/<id> and for the cover letters under
 * it. No résumé or letter content ever reaches it.
 */
import { O, S } from "@mobily/ts-belt";
import { CONTRIBUTORS_PATH } from "../src/lib/contributors";
import { DESKTOP_FEEDBACK_PATH } from "../src/lib/feedback/desktop-feedback";
import { SIMILAR_ISSUES_PATH } from "../src/lib/feedback/similar-issues";
import { STARS_PATH } from "../src/lib/github-stars";
import { appPageFor, legacyTarget } from "../src/lib/route-rules";
import { serveContributors } from "./contributors";
import {
  type DesktopFeedbackEnv,
  serveDesktopFeedback,
} from "./desktop-feedback";
import { FeedbackError, fileFeedback } from "./feedback";
import { localeRedirect } from "./locale";
import {
  markdownTwin,
  serveMarkdown,
  variesOnAccept,
  wantsMarkdown,
} from "./markdown";
import { serveSimilarIssues } from "./similar-issues";
import { serveStars } from "./stars";

// Cloudflare finds a Durable Object class by its export from this file.
export { DesktopFeedbackGate } from "./desktop-feedback-gate";

export interface Env extends DesktopFeedbackEnv {
  ASSETS: { fetch(request: Request): Promise<Response> };
  TURNSTILE_SECRET_KEY?: string;
}

// English used to answer under /en as well. Old links still open /en/feedback,
// so the prefix forwards instead of reading a 404.
const LEGACY_DEFAULT_PREFIX = /^\/en(?=\/|$)/;

async function relayFeedback(
  request: Request,
  env: Env,
  context: { waitUntil(promise: Promise<unknown>): void },
) {
  try {
    const url = await fileFeedback(request, env, context);
    return Response.json({ url }, { status: 201 });
  } catch (error) {
    if (error instanceof FeedbackError) {
      return Response.json({ error: error.message }, { status: error.status });
    }
    throw error;
  }
}

export default {
  async fetch(
    request: Request,
    env: Env,
    context: { waitUntil(promise: Promise<unknown>): void },
  ): Promise<Response> {
    const url = new URL(request.url);

    if (url.pathname === SIMILAR_ISSUES_PATH) {
      if (request.method !== "GET") {
        return new Response(null, { status: 405, headers: { Allow: "GET" } });
      }
      return serveSimilarIssues(request, env, context);
    }

    if (url.pathname === CONTRIBUTORS_PATH) {
      if (request.method !== "GET") {
        return new Response(null, { status: 405, headers: { Allow: "GET" } });
      }
      return serveContributors(request, env, context);
    }

    if (url.pathname === STARS_PATH) {
      if (request.method !== "GET") {
        return new Response(null, { status: 405, headers: { Allow: "GET" } });
      }
      return serveStars(request, env, context);
    }

    if (url.pathname === "/api/feedback") {
      if (request.method !== "POST") {
        return new Response(null, { status: 405, headers: { Allow: "POST" } });
      }
      return relayFeedback(request, env, context);
    }

    if (url.pathname === DESKTOP_FEEDBACK_PATH) {
      return serveDesktopFeedback(request, env, context);
    }

    if (LEGACY_DEFAULT_PREFIX.test(url.pathname)) {
      const target = new URL(url);
      target.pathname =
        S.replaceByRe(url.pathname, LEGACY_DEFAULT_PREFIX, "") || "/";
      return Response.redirect(target.href, 308);
    }

    const legacy = legacyTarget(url);
    if (legacy) return Response.redirect(legacy.href, 301);

    const twin = markdownTwin(url.pathname);
    if (O.isSome(twin) && wantsMarkdown(request)) {
      return serveMarkdown(request, twin, env.ASSETS);
    }

    const redirect = localeRedirect(request, url);
    if (redirect) return redirect;
    const page = appPageFor(url.pathname);
    if (!page) {
      const response = await env.ASSETS.fetch(request);
      return O.isSome(twin) ? variesOnAccept(response) : response;
    }
    return unindexed(
      await env.ASSETS.fetch(new Request(new URL(page, url), request)),
    );
  },
};

// One résumé's address serves the workspace page, whose canonical is /workspace.
// Search engines must not list each id as a copy of it.
function unindexed(response: Response): Response {
  const copy = new Response(response.body, response);
  copy.headers.set("X-Robots-Tag", "noindex");
  return copy;
}
