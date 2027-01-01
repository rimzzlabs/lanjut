import { micromark } from "micromark";
import { gfm, gfmHtml } from "micromark-extension-gfm";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fileFeedback } from "../worker/feedback";

const ENV = {
  ASSETS: { fetch: async () => new Response("page") },
  GITHUB_ISSUE_TOKEN: "fake-token",
  TURNSTILE_SECRET_KEY: "fake-secret",
  RESEND_API_KEY: "fake-key",
  NOTIFY_FROM: "from@example.test",
  NOTIFY_TO: "to@example.test",
};

const PAYLOAD = {
  report: {
    kind: "bug",
    title: "Ask\r\n@octocat",
    area: "pdf",
    steps: "@octocat <img src=x> [a](https://x.test)",
    expected: "A **photo**",
    actual: "```\n#1",
    frequency: "always",
    name: "@octocat",
  },
  details: { app: "@octocat" },
  turnstileToken: "token",
};

const sent: { host: string; body: string }[] = [];
let human = true;

/** Turnstile, GitHub, and Resend, all fake. No test reaches the network. */
async function fakeFetch(input: RequestInfo | URL, init: RequestInit = {}) {
  const { host } = new URL(String(input));
  sent.push({ host, body: String(init.body) });
  if (host === "challenges.cloudflare.com") {
    return Response.json({ success: human });
  }
  if (host === "api.github.com") {
    return Response.json({ html_url: "https://github.test/1" });
  }
  if (host === "api.resend.com") return Response.json({ id: "email" });
  throw new Error(`Unexpected request to ${host}`);
}

function bodyFor(host: string) {
  return JSON.parse(sent.find((one) => one.host === host)?.body ?? "null");
}

async function send(payload: object) {
  const work: Promise<unknown>[] = [];
  const request = new Request("https://lanjut.test/api/feedback", {
    method: "POST",
    body: JSON.stringify(payload),
  });
  const url = await fileFeedback(request, ENV, {
    waitUntil: (promise) => {
      work.push(promise);
    },
  });
  await Promise.all(work);
  return url;
}

beforeEach(() => {
  sent.length = 0;
  human = true;
  vi.stubGlobal("fetch", vi.fn(fakeFetch));
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("POST /api/feedback", () => {
  it("posts what a request holds as text, whatever sent it", async () => {
    expect(await send(PAYLOAD)).toBe("https://github.test/1");
    const issue = bodyFor("api.github.com");
    expect(issue.title).toBe("bug: Ask `@octocat`");
    const html = micromark(issue.body, {
      allowDangerousHtml: true,
      extensions: [gfm()],
      htmlExtensions: [gfmHtml()],
    });
    expect(html).toContain("A <strong>photo</strong>");
    expect(html).not.toMatch(/<(?:img|a|pre)\b/);
    expect(html.replace(/<code>.*?<\/code>/g, "")).not.toMatch(/@|#1/);
  });

  it("emails the same report as plain text", async () => {
    await send(PAYLOAD);
    const email = bodyFor("api.resend.com");
    expect(email.subject).toBe("New feedback: bug: Ask `@octocat`");
    expect(email.html).toContain("&lt;img src=x&gt;");
    expect(email.html).not.toMatch(/<img|href="https:\/\/x\.test/);
    expect(email.html).toContain("A photo");
  });

  it("files nothing without a Turnstile token, or with a refused one", async () => {
    const { turnstileToken: _token, ...rest } = PAYLOAD;
    await expect(send(rest)).rejects.toMatchObject({ status: 400 });
    human = false;
    await expect(send(PAYLOAD)).rejects.toMatchObject({ status: 403 });
    expect(bodyFor("api.github.com")).toBeNull();
  });
});
