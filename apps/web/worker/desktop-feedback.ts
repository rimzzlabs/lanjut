import { A, O, pipe, S } from "@mobily/ts-belt";
import {
  buildDesktopFeedback,
  DESKTOP_FEEDBACK_MAX_BYTES,
  type DesktopFeedbackCode,
  type DesktopFeedbackPayload,
  desktopFeedbackPayloadSchema,
} from "../src/lib/feedback/desktop-feedback";
import type { GateDecision } from "../src/lib/feedback/desktop-feedback-gate";
import { buildFeedbackOutline } from "../src/lib/feedback/feedback-issue";
import {
  askGate,
  type GateNamespace,
  settleGate,
} from "./desktop-feedback-gate";
import { postGithubIssue } from "./github-issue";
import { type NotifyEnv, notifyFeedback } from "./notify";

/** GitHub must answer well inside the 30 seconds that `waitUntil` gives. */
const GITHUB_TIMEOUT = 10_000;
const MIN_KEY_LENGTH = 32;

export interface DesktopFeedbackEnv extends NotifyEnv {
  GITHUB_ISSUE_TOKEN?: string;
  /** The endpoint is off unless this is exactly "on". */
  DESKTOP_FEEDBACK?: string;
  /** Keys the hashes of addresses and reports. At least 32 characters. */
  FEEDBACK_HASH_KEY?: string;
  DESKTOP_FEEDBACK_GATE?: GateNamespace;
}

interface WaitUntil {
  waitUntil(promise: Promise<unknown>): void;
}

interface Settings {
  githubToken: string;
  hashKey: string;
  gate: GateNamespace;
}

const STATUS: Record<DesktopFeedbackCode, number> = {
  "feedback-disabled": 503,
  "method-not-allowed": 405,
  "unsupported-media-type": 415,
  "payload-too-large": 413,
  "invalid-payload": 400,
  "id-reused": 409,
  "in-progress": 409,
  "rate-limited": 429,
  "daily-limit": 429,
  "github-error": 502,
  "github-unconfirmed": 502,
  "limiter-unavailable": 503,
};

const NO_STORE = { "Cache-Control": "no-store" };

function refuse(
  error: DesktopFeedbackCode,
  headers: Record<string, string> = {},
): Response {
  return Response.json(
    { error },
    { status: STATUS[error], headers: { ...NO_STORE, ...headers } },
  );
}

function answerFiled(url: string, status: 200 | 201): Response {
  return Response.json({ url }, { status, headers: NO_STORE });
}

function settingsOf(env: DesktopFeedbackEnv): O.Option<Settings> {
  const githubToken = env.GITHUB_ISSUE_TOKEN;
  const hashKey = env.FEEDBACK_HASH_KEY ?? "";
  const gate = env.DESKTOP_FEEDBACK_GATE;
  if (env.DESKTOP_FEEDBACK !== "on") return O.None;
  if (!githubToken || !gate || hashKey.length < MIN_KEY_LENGTH) return O.None;
  return O.Some({ githubToken, hashKey, gate });
}

function isJson(request: Request): boolean {
  const [type = ""] = S.split(request.headers.get("content-type") ?? "", ";");
  return S.toLowerCase(S.trim(type)) === "application/json";
}

async function readChunks(
  reader: ReadableStreamDefaultReader<Uint8Array<ArrayBuffer>>,
  room: number,
  chunks: ReadonlyArray<Uint8Array<ArrayBuffer>> = [],
): Promise<O.Option<ReadonlyArray<Uint8Array<ArrayBuffer>>>> {
  const { done, value } = await reader.read();
  if (done) return O.Some(chunks);
  if (value.byteLength > room) {
    await reader.cancel();
    return O.None;
  }
  return readChunks(reader, room - value.byteLength, A.append(chunks, value));
}

/**
 * The body as text, or None when it is over the limit. A sender can leave
 * Content-Length out, so the bytes are counted as they come in too.
 */
async function readBody(request: Request): Promise<O.Option<string>> {
  const declared = Number(request.headers.get("content-length") ?? 0);
  if (declared > DESKTOP_FEEDBACK_MAX_BYTES) return O.None;
  if (!request.body) return O.Some("");
  const chunks = await readChunks(
    request.body.getReader(),
    DESKTOP_FEEDBACK_MAX_BYTES,
  );
  if (O.isNone(chunks)) return O.None;
  return O.Some(await new Blob([...chunks]).text());
}

function parsePayload(text: string): O.Option<DesktopFeedbackPayload> {
  try {
    const result = desktopFeedbackPayloadSchema.safeParse(JSON.parse(text));
    return result.success ? O.Some(result.data) : O.None;
  } catch {
    return O.None;
  }
}

/**
 * The part of an address that one sender holds. A provider gives a home a
 * whole IPv6 /64, so all of its addresses count as one.
 */
export function senderOf(address: string): string {
  if (!S.includes(address, ":") || S.includes(address, ".")) return address;
  const [head = "", tail] = S.split(address, "::");
  const groupsOf = (part: string) => A.filter(S.split(part, ":"), S.isNotEmpty);
  const start = groupsOf(head);
  const end = groupsOf(tail ?? "");
  const missing = Math.max(0, 8 - A.length(start) - A.length(end));
  return pipe(
    [...start, ...A.make(missing, "0"), ...end],
    A.take(4),
    A.map((group) => Number.parseInt(group, 16).toString(16)),
    A.join(":"),
  );
}

async function keyedHash(key: string, text: string): Promise<string> {
  const encoder = new TextEncoder();
  const hmac = await crypto.subtle.importKey(
    "raw",
    encoder.encode(key),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  const signature = await crypto.subtle.sign(
    "HMAC",
    hmac,
    encoder.encode(text),
  );
  return pipe(
    [...new Uint8Array(signature)],
    A.map((byte) => byte.toString(16).padStart(2, "0")),
    A.join(""),
  );
}

async function decisionFor(
  settings: Settings,
  payload: DesktopFeedbackPayload,
  attempt: { key: string; address: string | null },
): Promise<O.Option<GateDecision>> {
  if (!attempt.address) return O.None;
  try {
    const [address, report] = await Promise.all([
      keyedHash(settings.hashKey, `address:${senderOf(attempt.address)}`),
      keyedHash(settings.hashKey, `report:${JSON.stringify(payload.report)}`),
    ]);
    return O.Some(
      await askGate(settings.gate, {
        key: attempt.key,
        id: payload.id,
        address,
        report,
      }),
    );
  } catch (error) {
    console.error("The desktop feedback limiter failed:", error);
    return O.None;
  }
}

async function remember(
  settings: Settings,
  key: string,
  outcome: { url: string } | "refused",
): Promise<void> {
  try {
    await settleGate(settings.gate, key, outcome);
  } catch (error) {
    console.error("The desktop feedback result was not saved:", error);
  }
}

/** The address of the new issue, "refused", or None when nobody can tell. */
async function openIssue(
  token: string,
  issue: Parameters<typeof postGithubIssue>[1],
): Promise<O.Option<{ url: string } | "refused">> {
  try {
    const response = await postGithubIssue(
      token,
      issue,
      AbortSignal.timeout(GITHUB_TIMEOUT),
    );
    if (response.status >= 400 && response.status < 500) {
      return O.Some("refused");
    }
    if (!response.ok) return O.None;
    const created = (await response.json()) as { html_url?: string };
    return created.html_url ? O.Some({ url: created.html_url }) : O.None;
  } catch {
    return O.None;
  }
}

async function fileReport(
  env: DesktopFeedbackEnv,
  context: WaitUntil,
  settings: Settings,
  admitted: { payload: DesktopFeedbackPayload; key: string },
): Promise<Response> {
  const { report, details, issue } = buildDesktopFeedback(admitted.payload);
  const outcome = await openIssue(settings.githubToken, issue);
  // The gate keeps the report as sent, so a retry cannot file it twice.
  if (O.isNone(outcome)) return refuse("github-unconfirmed");
  await remember(settings, admitted.key, outcome);
  if (outcome === "refused") return refuse("github-error");
  context.waitUntil(
    notifyFeedback(env, {
      issue,
      outline: buildFeedbackOutline(report, details),
      url: outcome.url,
    }),
  );
  return answerFiled(outcome.url, 201);
}

/** Answers POST /api/feedback/desktop. The contract: docs/desktop-feedback.md. */
export async function serveDesktopFeedback(
  request: Request,
  env: DesktopFeedbackEnv,
  context: WaitUntil,
): Promise<Response> {
  const settings = settingsOf(env);
  if (O.isNone(settings)) return refuse("feedback-disabled");
  if (request.method !== "POST") {
    return refuse("method-not-allowed", { Allow: "POST" });
  }
  if (!isJson(request)) return refuse("unsupported-media-type");
  const body = await readBody(request);
  if (O.isNone(body)) return refuse("payload-too-large");
  const payload = parsePayload(body);
  if (O.isNone(payload)) return refuse("invalid-payload");

  const key = crypto.randomUUID();
  const decision = await decisionFor(settings, payload, {
    key,
    address: request.headers.get("cf-connecting-ip"),
  });
  if (O.isNone(decision)) return refuse("limiter-unavailable");
  switch (decision.kind) {
    case "admitted": {
      // The app may hang up first. The work must still reach its end, or a
      // filed issue would not be written down.
      const work = fileReport(env, context, settings, { payload, key });
      context.waitUntil(work);
      return work;
    }
    case "filed":
      return answerFiled(decision.url, 200);
    case "in-progress":
    case "rate-limited":
    case "daily-limit":
      return refuse(decision.kind, {
        "Retry-After": String(decision.retryAfter),
      });
    case "id-reused":
    case "github-unconfirmed":
      return refuse(decision.kind);
    default:
      return refuse("limiter-unavailable");
  }
}
