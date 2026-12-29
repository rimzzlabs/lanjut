import { A, O, pipe } from "@mobily/ts-belt";

const SECOND = 1000;
export const MINUTE = 60 * SECOND;
export const HOUR = 60 * MINUTE;
export const DAY = 24 * HOUR;

/** The limits of the desktop feedback endpoint. Every window slides. */
export const DESKTOP_FEEDBACK_LIMITS = {
  addressPerMinute: 2,
  addressPerHour: 6,
  allPerDay: 30,
} as const;

/** How long a report can wait for GitHub before its result counts as lost. */
export const PENDING_TIME = MINUTE;

/**
 * One report that the gate let through in the last day. It holds no text and
 * no address: `report` and `address` are keyed hashes, and `address` goes
 * after an hour. A report that GitHub refused loses its `id` and `report`, so
 * it can be sent again, but it still counts.
 */
export interface Attempt {
  /** Names this attempt for `settle`. */
  key: string;
  at: number;
  address?: string;
  id?: string;
  report?: string;
  url?: string;
}

export interface GateRequest {
  key: string;
  id?: string;
  report: string;
  address: string;
}

export type GateDecision =
  | { kind: "admitted" }
  | { kind: "filed"; url: string }
  | { kind: "in-progress"; retryAfter: number }
  | { kind: "github-unconfirmed" }
  | { kind: "id-reused" }
  | { kind: "rate-limited"; retryAfter: number }
  | { kind: "daily-limit"; retryAfter: number };

/** What GitHub did with an admitted report: its address, or a clear refusal. */
export type GateOutcome = { url: string } | "refused";

type Attempts = ReadonlyArray<Attempt>;

/** The attempts that still count, with each address hash gone after an hour. */
export function forgetOld(attempts: Attempts, now: number): Attempts {
  return pipe(
    attempts,
    A.filter((attempt) => attempt.at > now - DAY),
    A.map((attempt) =>
      attempt.at > now - HOUR ? attempt : { ...attempt, address: undefined },
    ),
  );
}

/** When `forgetOld` next has something to remove. */
export function nextForget(attempts: Attempts): O.Option<number> {
  if (A.isEmpty(attempts)) return O.None;
  return O.Some(
    Math.min(
      ...A.map(
        attempts,
        (attempt) => attempt.at + (attempt.address ? HOUR : DAY),
      ),
    ),
  );
}

function secondsUntil(time: number, now: number): number {
  return Math.max(1, Math.ceil((time - now) / SECOND));
}

/** The seconds until one more fits in the window, or None if one fits now. */
function waitFor(
  attempts: Attempts,
  limit: number,
  window: number,
  now: number,
): O.Option<number> {
  return pipe(
    attempts,
    A.map((attempt) => attempt.at),
    A.filter((at) => at > now - window),
    A.sort((a, b) => b - a),
    A.get(limit - 1),
    O.map((at) => secondsUntil(at + window, now)),
  );
}

function knownResult(attempt: Attempt, now: number): GateDecision {
  if (attempt.url !== undefined) return { kind: "filed", url: attempt.url };
  const lostAt = attempt.at + PENDING_TIME;
  if (now >= lostAt) return { kind: "github-unconfirmed" };
  return { kind: "in-progress", retryAfter: secondsUntil(lostAt, now) };
}

function decide(
  attempts: Attempts,
  request: GateRequest,
  now: number,
): GateDecision {
  const sameId = A.find(
    attempts,
    (attempt) => request.id !== undefined && attempt.id === request.id,
  );
  if (O.isSome(sameId) && sameId.report !== request.report) {
    return { kind: "id-reused" };
  }
  const sameReport = A.find(
    attempts,
    (attempt) => attempt.report === request.report,
  );
  if (O.isSome(sameReport)) return knownResult(sameReport, now);

  const { addressPerMinute, addressPerHour, allPerDay } =
    DESKTOP_FEEDBACK_LIMITS;
  const own = A.filter(
    attempts,
    (attempt) => attempt.address === request.address,
  );
  const hourly = waitFor(own, addressPerHour, HOUR, now);
  if (O.isSome(hourly)) return { kind: "rate-limited", retryAfter: hourly };
  const short = waitFor(own, addressPerMinute, MINUTE, now);
  if (O.isSome(short)) return { kind: "rate-limited", retryAfter: short };
  const daily = waitFor(attempts, allPerDay, DAY, now);
  if (O.isSome(daily)) return { kind: "daily-limit", retryAfter: daily };
  return { kind: "admitted" };
}

/**
 * Decides on one report, and counts it only when it is let through. So the
 * list never holds more than the daily limit, and one list answers for every
 * limit, for repeated reports, and for retries.
 */
export function admit(
  stored: Attempts,
  request: GateRequest,
  now: number,
): { decision: GateDecision; attempts: Attempts } {
  const attempts = forgetOld(stored, now);
  const decision = decide(attempts, request, now);
  if (decision.kind !== "admitted") return { decision, attempts };
  return { decision, attempts: A.append(attempts, { ...request, at: now }) };
}

/** Writes down what GitHub did with an admitted report. */
export function settle(
  attempts: Attempts,
  key: string,
  outcome: GateOutcome,
): Attempts {
  return A.map(attempts, (attempt) => {
    if (attempt.key !== key) return attempt;
    if (outcome === "refused") {
      return { ...attempt, id: undefined, report: undefined };
    }
    return { ...attempt, url: outcome.url };
  });
}
