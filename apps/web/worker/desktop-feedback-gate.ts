import { A, O } from "@mobily/ts-belt";
import {
  type Attempt,
  admit,
  forgetOld,
  type GateDecision,
  type GateOutcome,
  type GateRequest,
  nextForget,
  settle,
} from "../src/lib/feedback/desktop-feedback-gate";

const ATTEMPTS = "attempts";

/** The parts of a Durable Object's storage that the gate uses. */
export interface GateStorage {
  kv: {
    get(key: string): unknown;
    put(key: string, value: unknown): void;
    delete(key: string): boolean;
  };
  setAlarm(time: number): Promise<void>;
}

interface FetchStub {
  fetch(url: string, init: RequestInit): Promise<Response>;
}

export interface GateNamespace {
  idFromName(name: string): unknown;
  get(id: unknown): FetchStub;
}

type GateMessage =
  | { action: "admit"; request: GateRequest }
  | { action: "settle"; key: string; outcome: GateOutcome };

/**
 * The one counter behind POST /api/feedback/desktop. Cloudflare runs a single
 * instance of it for the whole world and runs its code one event at a time.
 * The read, the decision, and the write below have no `await` between them,
 * so two requests can never take the same last place. An answer leaves only
 * after its write is on disk.
 */
export class DesktopFeedbackGate {
  readonly #storage: GateStorage;

  constructor(state: { storage: GateStorage }) {
    this.#storage = state.storage;
  }

  async fetch(request: Request): Promise<Response> {
    const message = (await request.json()) as GateMessage;
    if (message.action === "settle") {
      this.#write(settle(this.#read(), message.key, message.outcome));
      return Response.json({ kind: "settled" });
    }
    const { decision, attempts } = admit(
      this.#read(),
      message.request,
      Date.now(),
    );
    if (decision.kind === "admitted") {
      this.#write(attempts);
      await this.#scheduleForget(attempts);
    }
    return Response.json(decision);
  }

  /** Removes what is too old, also when no other report ever comes. */
  async alarm(): Promise<void> {
    const attempts = forgetOld(this.#read(), Date.now());
    this.#write(attempts);
    await this.#scheduleForget(attempts);
  }

  #read(): ReadonlyArray<Attempt> {
    return (this.#storage.kv.get(ATTEMPTS) ?? []) as ReadonlyArray<Attempt>;
  }

  #write(attempts: ReadonlyArray<Attempt>): void {
    if (A.isEmpty(attempts)) {
      this.#storage.kv.delete(ATTEMPTS);
      return;
    }
    this.#storage.kv.put(ATTEMPTS, attempts);
  }

  async #scheduleForget(attempts: ReadonlyArray<Attempt>): Promise<void> {
    const time = nextForget(attempts);
    if (O.isSome(time)) await this.#storage.setAlarm(time);
  }
}

async function send(
  namespace: GateNamespace,
  message: GateMessage,
): Promise<unknown> {
  const response = await namespace
    .get(namespace.idFromName("all"))
    .fetch("https://gate/", { method: "POST", body: JSON.stringify(message) });
  if (!response.ok) throw new Error(`The gate answered ${response.status}`);
  return response.json();
}

export async function askGate(
  namespace: GateNamespace,
  request: GateRequest,
): Promise<GateDecision> {
  return (await send(namespace, { action: "admit", request })) as GateDecision;
}

export async function settleGate(
  namespace: GateNamespace,
  key: string,
  outcome: GateOutcome,
): Promise<void> {
  await send(namespace, { action: "settle", key, outcome });
}
