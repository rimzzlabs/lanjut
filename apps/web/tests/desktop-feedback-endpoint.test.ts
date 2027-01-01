import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  DESKTOP_FEEDBACK_LIMITS,
  HOUR,
  MINUTE,
} from "../src/lib/feedback/desktop-feedback-gate";

// `similar-issues.ts` reads the Workers cache as it loads.
vi.stubGlobal("caches", { default: {} });
const { default: worker, DesktopFeedbackGate } = await import(
  "../worker/index"
);
const { senderOf } = await import("../worker/desktop-feedback");

const START = Date.UTC(2027, 0, 1, 12);
const { addressPerMinute, addressPerHour, allPerDay } = DESKTOP_FEEDBACK_LIMITS;

const REPORT = {
  kind: "bug",
  title: "The PDF misses my photo",
  area: "pdf",
  steps: "Add a photo.",
  expected: "The photo shows.",
  actual: "No photo.",
  frequency: "always",
  name: "",
};
const DETAILS = { app: "2.0.0", os: "Windows 11" };

type Outbound = (url: string, init: RequestInit) => Promise<Response>;

/** GitHub, Resend, and Turnstile, all fake. No test reaches the network. */
const github = vi.fn<Outbound>();
const email = vi.fn<Outbound>();
const turnstile = vi.fn<Outbound>();

function fakeFetch(input: RequestInfo | URL, init: RequestInit = {}) {
  const url = String(input instanceof Request ? input.url : input);
  if (url.startsWith("https://api.github.com/")) return github(url, init);
  if (url.startsWith("https://api.resend.com/")) return email(url, init);
  if (url.startsWith("https://challenges.cloudflare.com/")) {
    return turnstile(url, init);
  }
  throw new Error(`Unexpected request to ${url}`);
}

function makeGate() {
  const stored = new Map<string, unknown>();
  const setAlarm = vi.fn(async (_time: number) => {});
  const gate = new DesktopFeedbackGate({
    storage: {
      kv: {
        get: (key) => structuredClone(stored.get(key)),
        put: (key, value) => {
          stored.set(key, structuredClone(value));
        },
        delete: (key) => stored.delete(key),
      },
      setAlarm,
    },
  });
  const namespace = {
    idFromName: (name: string) => name,
    get: () => ({
      fetch: (url: string, init: RequestInit) =>
        gate.fetch(new Request(url, init)),
    }),
  };
  return { gate, namespace, stored, setAlarm };
}

/** The background work of the running test, which must end inside it. */
const waiting: Promise<unknown>[] = [];

function setUp(overrides: Record<string, unknown> = {}) {
  const made = makeGate();
  const env = {
    ASSETS: { fetch: async () => new Response("page") },
    DESKTOP_FEEDBACK: "on",
    GITHUB_ISSUE_TOKEN: "fake-token",
    FEEDBACK_HASH_KEY: "k".repeat(32),
    RESEND_API_KEY: "fake-key",
    NOTIFY_FROM: "from@example.test",
    NOTIFY_TO: "to@example.test",
    DESKTOP_FEEDBACK_GATE: made.namespace,
    ...overrides,
  };
  const context = {
    waitUntil: (work: Promise<unknown>) => {
      waiting.push(work);
    },
  };
  const send = (request: Request) => worker.fetch(request, env, context);
  return { ...made, send };
}

interface Sent {
  ip?: string;
  id?: string;
  title?: string;
}

function post(sent: Sent = {}, path = "/api/feedback/desktop"): Request {
  const { ip = "203.0.113.1", id, title = REPORT.title } = sent;
  return new Request(`https://lanjut.test${path}`, {
    method: "POST",
    headers: { "Content-Type": "application/json", "CF-Connecting-IP": ip },
    body: JSON.stringify({
      id,
      report: { ...REPORT, title },
      details: DETAILS,
    }),
  });
}

async function answerOf(response: Response) {
  return { status: response.status, body: await response.json() };
}

beforeEach(() => {
  vi.useFakeTimers({ now: START, toFake: ["Date"] });
  vi.stubGlobal("fetch", vi.fn(fakeFetch));
  vi.spyOn(console, "error").mockImplementation(() => {});
  let number = 0;
  github.mockReset().mockImplementation(async () => {
    number += 1;
    return Response.json(
      { html_url: `https://github.test/issues/${number}` },
      { status: 201 },
    );
  });
  email.mockReset().mockImplementation(async () => Response.json({ id: "e" }));
  turnstile
    .mockReset()
    .mockImplementation(async () => Response.json({ success: false }));
});

afterEach(async () => {
  await Promise.all(waiting.splice(0));
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("a report from the desktop app", () => {
  it("files one issue and sends one email", async () => {
    const { send } = setUp();
    const response = await send(post());
    expect(response.headers.get("cache-control")).toBe("no-store");
    expect(response.headers.has("access-control-allow-origin")).toBe(false);
    expect(await answerOf(response)).toEqual({
      status: 201,
      body: { url: "https://github.test/issues/1" },
    });
    await Promise.all(waiting);
    expect(email).toHaveBeenCalledTimes(1);
    const [, init] = github.mock.calls[0] ?? [];
    const issue = JSON.parse(String(init?.body));
    expect(issue.title).toBe("bug: The PDF misses my photo");
    expect(issue.body).toContain("| Platform | Desktop |");
  });

  it("files its formatted answers as the web form does", async () => {
    const steps =
      "1. **Add** a photo\n   - _here_\n2. Ask @octocat <img src=x>";
    const request = new Request("https://lanjut.test/api/feedback/desktop", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "CF-Connecting-IP": "203.0.113.1",
      },
      body: JSON.stringify({ report: { ...REPORT, steps }, details: DETAILS }),
    });
    expect((await setUp().send(request)).status).toBe(201);
    await Promise.all(waiting);
    const [, init] = github.mock.calls[0] ?? [];
    expect(JSON.parse(String(init?.body)).body).toContain(
      "1. <strong>Add</strong> a photo\n   - <em>here</em>\n2. Ask `@octocat` \\<img src=x\\>\n",
    );
    const [, mail] = email.mock.calls[0] ?? [];
    expect(JSON.parse(String(mail?.body)).html).not.toMatch(/<img/);
  });

  it("answers before the email is out", async () => {
    const held = Promise.withResolvers<Response>();
    email.mockImplementation(() => held.promise);
    expect((await setUp().send(post())).status).toBe(201);
    held.resolve(Response.json({ id: "e" }));
  });

  it("stores no address and no text of the report", async () => {
    const { send, stored } = setUp();
    await send(post());
    const kept = JSON.stringify([...stored.values()]);
    expect(kept).toContain("https://github.test/issues/1");
    expect(kept).not.toContain("203.0.113.1");
    expect(kept).not.toContain("photo");
  });
});

describe("the off state", () => {
  it.each([
    ["the setting is missing", { DESKTOP_FEEDBACK: undefined }],
    ["the setting is not exactly on", { DESKTOP_FEEDBACK: "true" }],
    ["the GitHub token is missing", { GITHUB_ISSUE_TOKEN: undefined }],
    ["the hash key is missing", { FEEDBACK_HASH_KEY: undefined }],
    ["the hash key is short", { FEEDBACK_HASH_KEY: "short" }],
    ["the limiter is missing", { DESKTOP_FEEDBACK_GATE: undefined }],
  ])("refuses when %s", async (_name, overrides) => {
    const { send } = setUp(overrides);
    expect(await answerOf(await send(post()))).toEqual({
      status: 503,
      body: { error: "feedback-disabled" },
    });
    expect(github).not.toHaveBeenCalled();
  });
});

describe("a request that is not a report", () => {
  const URL_ = "https://lanjut.test/api/feedback/desktop";

  it("refuses another method, a CORS preflight included", async () => {
    const { send } = setUp();
    for (const method of ["GET", "OPTIONS"]) {
      const response = await send(new Request(URL_, { method }));
      expect(response.headers.get("allow")).toBe("POST");
      expect(response.headers.has("access-control-allow-origin")).toBe(false);
      expect(await answerOf(response)).toEqual({
        status: 405,
        body: { error: "method-not-allowed" },
      });
    }
  });

  it.each(["text/plain", "text/plain; application/json", ""])(
    "refuses the content type %j",
    async (type) => {
      const request = post();
      request.headers.set("Content-Type", type);
      expect(await answerOf(await setUp().send(request))).toEqual({
        status: 415,
        body: { error: "unsupported-media-type" },
      });
    },
  );

  function raw(body: BodyInit, headers: Record<string, string> = {}) {
    return new Request(URL_, {
      method: "POST",
      headers: { "Content-Type": "application/json", ...headers },
      body,
      duplex: "half",
    } as RequestInit);
  }

  it("refuses a body that declares too many bytes, and does not read it", async () => {
    const request = raw("{}", { "Content-Length": "40961" });
    expect((await setUp().send(request)).status).toBe(413);
    expect(request.bodyUsed).toBe(false);
  });

  it("stops reading an endless body that declares no length", async () => {
    let pulled = 0;
    const body = new ReadableStream({
      pull(controller) {
        pulled += 1;
        controller.enqueue(new Uint8Array(8 * 1024));
      },
    });
    expect(await answerOf(await setUp().send(raw(body)))).toEqual({
      status: 413,
      body: { error: "payload-too-large" },
    });
    expect(pulled).toBeLessThan(10);
  });

  it("refuses broken JSON, an empty body, and a report with a missing field", async () => {
    const { send, stored } = setUp();
    for (const body of ["{", "", JSON.stringify({ report: REPORT })]) {
      expect(await answerOf(await send(raw(body)))).toEqual({
        status: 400,
        body: { error: "invalid-payload" },
      });
    }
    expect(stored.size).toBe(0);
  });
});

describe("the limits", () => {
  async function fill(
    send: (request: Request) => Promise<Response>,
    count: number,
    step: number,
  ) {
    for (let index = 0; index < count; index += 1) {
      const response = await send(post({ title: `Report ${index}` }));
      expect(response.status).toBe(201);
      vi.advanceTimersByTime(step);
    }
  }

  it("holds one address to its limit per minute, then lets it through", async () => {
    const { send } = setUp();
    await fill(send, addressPerMinute, 0);
    const refused = await send(post({ title: "One more" }));
    expect(refused.headers.get("retry-after")).toBe("60");
    expect(await answerOf(refused)).toEqual({
      status: 429,
      body: { error: "rate-limited" },
    });
    expect((await send(post({ title: "x", ip: "203.0.113.2" }))).status).toBe(
      201,
    );
    vi.advanceTimersByTime(MINUTE);
    expect((await send(post({ title: "One more" }))).status).toBe(201);
  });

  it("holds one address to its limit per hour, then lets it through", async () => {
    const { send } = setUp();
    await fill(send, addressPerHour, MINUTE);
    const refused = await send(post({ title: "One more" }));
    expect(refused.status).toBe(429);
    const wait = Number(refused.headers.get("retry-after"));
    expect(wait).toBe((HOUR - addressPerHour * MINUTE) / 1000);
    vi.advanceTimersByTime(wait * 1000 - 1);
    expect((await send(post({ title: "One more" }))).status).toBe(429);
    vi.advanceTimersByTime(1);
    expect((await send(post({ title: "One more" }))).status).toBe(201);
  });

  it("counts one IPv6 network as one address", async () => {
    const { send } = setUp();
    const from = (end: string, title: string) =>
      send(post({ ip: `2001:db8:1:2::${end}`, title }));
    expect((await from("1", "a")).status).toBe(201);
    expect((await from("2", "b")).status).toBe(201);
    expect((await from("3", "c")).status).toBe(429);
  });

  it("lets exactly the daily limit through, also in parallel, then resets", async () => {
    const { send } = setUp();
    const responses = await Promise.all(
      Array.from({ length: allPerDay + 15 }, (_, index) =>
        send(post({ ip: `198.51.100.${index}`, title: `Report ${index}` })),
      ),
    );
    await Promise.all(waiting);
    const codes = responses.map((response) => response.status);
    expect(codes.filter((code) => code === 201)).toHaveLength(allPerDay);
    expect(codes.filter((code) => code === 429)).toHaveLength(15);
    expect(github).toHaveBeenCalledTimes(allPerDay);
    expect(email).toHaveBeenCalledTimes(allPerDay);

    const late = () => send(post({ ip: "192.0.2.1", title: "Late" }));
    const refused = await late();
    expect(refused.headers.get("retry-after")).toBe("86400");
    expect(await answerOf(refused)).toEqual({
      status: 429,
      body: { error: "daily-limit" },
    });
    vi.advanceTimersByTime(24 * HOUR - 1);
    expect((await late()).status).toBe(429);
    vi.advanceTimersByTime(1);
    expect((await late()).status).toBe(201);
  });

  it("still counts a report that GitHub refused", async () => {
    github.mockImplementation(async () => new Response("", { status: 401 }));
    const { send } = setUp();
    for (let index = 0; index < addressPerMinute; index += 1) {
      expect((await send(post())).status).toBe(502);
    }
    expect((await send(post())).status).toBe(429);
  });
});

describe("a limiter that fails", () => {
  const broken = (answer: () => Promise<Response>) => ({
    idFromName: () => "",
    get: () => ({ fetch: answer }),
  });

  it.each([
    [
      "it cannot be reached",
      async () => {
        throw new Error("down");
      },
    ],
    ["it answers an error", async () => new Response("", { status: 500 })],
    ["it answers something else", async () => Response.json({ ok: true })],
  ])("refuses the report when %s", async (_name, answer) => {
    const { send } = setUp({ DESKTOP_FEEDBACK_GATE: broken(answer) });
    expect(await answerOf(await send(post()))).toEqual({
      status: 503,
      body: { error: "limiter-unavailable" },
    });
    expect(github).not.toHaveBeenCalled();
  });

  it("refuses the report when the sender's address is unknown", async () => {
    const request = post();
    request.headers.delete("CF-Connecting-IP");
    expect((await setUp().send(request)).status).toBe(503);
  });
});

describe("a repeated report", () => {
  const ID = "0b6f6f0e-54c4-4c55-9d0c-0f4d3f1f7a10";

  it("answers a retry with the same id with the first issue", async () => {
    const { send } = setUp();
    await send(post({ id: ID }));
    for (let retry = 0; retry < 5; retry += 1) {
      expect(await answerOf(await send(post({ id: ID })))).toEqual({
        status: 200,
        body: { url: "https://github.test/issues/1" },
      });
    }
    expect(github).toHaveBeenCalledTimes(1);
  });

  it("answers the same text from another sender with the first issue", async () => {
    const { send } = setUp();
    await send(post());
    expect((await send(post({ ip: "203.0.113.9" }))).status).toBe(200);
    expect(github).toHaveBeenCalledTimes(1);
  });

  it("refuses an id that comes back with another report", async () => {
    const { send } = setUp();
    await send(post({ id: ID }));
    expect(await answerOf(await send(post({ id: ID, title: "New" })))).toEqual({
      status: 409,
      body: { error: "id-reused" },
    });
  });

  it("files one issue for parallel sends of one report", async () => {
    const held = Promise.withResolvers<Response>();
    github.mockImplementation(() => held.promise);
    const { send } = setUp();
    const both = [send(post({ id: ID })), send(post({ id: ID }))];
    const second = await Promise.race(both);
    expect(second.headers.get("retry-after")).toBe("60");
    expect(await answerOf(second)).toEqual({
      status: 409,
      body: { error: "in-progress" },
    });
    held.resolve(Response.json({ html_url: "https://github.test/issues/1" }));
    const codes = (await Promise.all(both)).map((response) => response.status);
    expect(codes.sort()).toEqual([201, 409]);
    expect(github).toHaveBeenCalledTimes(1);
  });

  it("lets a report through again after GitHub refused it", async () => {
    github.mockImplementationOnce(
      async () => new Response("", { status: 403 }),
    );
    const { send } = setUp();
    expect(await answerOf(await send(post({ id: ID })))).toEqual({
      status: 502,
      body: { error: "github-error" },
    });
    expect((await send(post({ id: ID }))).status).toBe(201);
  });

  it.each([
    [
      "the connection breaks",
      async () => {
        throw new Error("timeout");
      },
    ],
    ["GitHub answers a 5xx", async () => new Response("", { status: 504 })],
    ["the answer has no address", async () => Response.json({})],
  ])("never sends a report twice when %s", async (_name, answer) => {
    github.mockImplementation(answer);
    const { send } = setUp();
    const lost = { status: 502, body: { error: "github-unconfirmed" } };
    expect(await answerOf(await send(post({ id: ID })))).toEqual(lost);
    expect((await send(post({ id: ID }))).status).toBe(409);
    vi.advanceTimersByTime(MINUTE);
    expect(await answerOf(await send(post({ id: ID })))).toEqual(lost);
    expect(github).toHaveBeenCalledTimes(1);
    expect(email).not.toHaveBeenCalled();
  });
});

describe("the alarm of the limiter", () => {
  it("removes the address hash after an hour and the rest after a day", async () => {
    const { send, gate, stored, setAlarm } = setUp();
    await send(post());
    expect(setAlarm).toHaveBeenLastCalledWith(START + HOUR);
    vi.setSystemTime(START + HOUR);
    await gate.alarm();
    expect(stored.get("attempts")).toMatchObject([{ address: undefined }]);
    expect(setAlarm).toHaveBeenLastCalledWith(START + 24 * HOUR);
    vi.setSystemTime(START + 24 * HOUR);
    await gate.alarm();
    expect(stored.size).toBe(0);
    expect(setAlarm).toHaveBeenCalledTimes(2);
  });
});

describe("senderOf", () => {
  it("keeps an IPv4 address and cuts an IPv6 address to its /64", () => {
    expect(senderOf("203.0.113.1")).toBe("203.0.113.1");
    expect(senderOf("2001:DB8:1:2:3:4:5:6")).toBe("2001:db8:1:2");
    expect(senderOf("2001:db8::1")).toBe("2001:db8:0:0");
    expect(senderOf("::1")).toBe("0:0:0:0");
  });
});

describe("the web form's endpoint", () => {
  const secret = { TURNSTILE_SECRET_KEY: "fake-secret" };

  function webPost(turnstileToken?: string) {
    return new Request("https://lanjut.test/api/feedback", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ report: REPORT, turnstileToken }),
    });
  }

  it("still refuses a report without a Turnstile token", async () => {
    const { send } = setUp(secret);
    expect(await answerOf(await send(webPost()))).toEqual({
      status: 400,
      body: { error: "invalid-payload" },
    });
    const desktop = post({}, "/api/feedback");
    expect((await send(desktop)).status).toBe(400);
    expect(github).not.toHaveBeenCalled();
  });

  it("still refuses a token that Turnstile rejects", async () => {
    const { send } = setUp(secret);
    expect(await answerOf(await send(webPost("bad")))).toEqual({
      status: 403,
      body: { error: "verification-failed" },
    });
    expect(github).not.toHaveBeenCalled();
  });

  it("still files a verified report as Markdown, outside the desktop limits", async () => {
    turnstile.mockImplementation(async () => Response.json({ success: true }));
    const { send, stored } = setUp({ ...secret, DESKTOP_FEEDBACK: undefined });
    for (let index = 0; index < 5; index += 1) {
      expect((await send(webPost("good"))).status).toBe(201);
    }
    expect(stored.size).toBe(0);
    const [, init] = github.mock.calls[0] ?? [];
    expect(JSON.parse(String(init?.body)).body).toContain(
      "### What I did\n\nAdd a photo.\n\n",
    );
  });
});
