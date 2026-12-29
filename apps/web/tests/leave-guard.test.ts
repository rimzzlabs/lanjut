import { createProfile, type Resume, SEED_RESUME } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Both kinds of document are open at once here, over a disk that can fail.
const disk = vi.hoisted(() => ({
  resumes: new Map<string, unknown>(),
  letters: new Map<string, unknown>(),
  failing: false,
}));

vi.mock("@lanjut/resume/db", async () => {
  const { writeRevised, revisionOf } = await import(
    "@lanjut/resume/db/revision"
  );
  type Item = { id: string; revision?: number };
  const put =
    (items: () => Map<string, unknown>) =>
    async (value: Item, expected: number | "new" | "replace") => {
      if (disk.failing) throw new Error("full");
      return writeRevised({
        store: {
          get: async (key: string) => items().get(key) as Item,
          put: async (next: Item) => items().set(next.id, next),
        },
        done: Promise.resolve(),
        value,
        expected,
      });
    };
  return {
    revisionOf,
    getResume: async (id: string) => disk.resumes.get(id),
    getLetter: async (id: string) => disk.letters.get(id),
    putResume: put(() => disk.resumes),
    putLetter: put(() => disk.letters),
    getActiveProfileId: async () => null,
    setLastOpenedResumeId: async () => undefined,
    putLeftovers: async () => undefined,
  };
});

const { useResumeStore } = await import("@/lib/store/resume-store");
const { useLetterStore } = await import("@/lib/store/letter-store");
const { flushOpenDocuments } = await import("@/lib/store/persistence");
const { releaseOpenLetter } = await import("@/lib/store/letter-store");
const { releaseOpenResume } = await import("@/lib/store/resume-store-windows");
const guard = await import("@/lib/store/leave-guard-store");

const RESUME: Resume = { ...SEED_RESUME, id: "r", title: "r", revision: 1 };
const LETTER: CoverLetter = {
  ...createLetter({
    title: "l",
    date: "2026-12-30",
    profile: createProfile("Work", "p-1"),
    language: "en",
  }),
  id: "l",
  revision: 1,
};

const request = () => guard.useLeaveGuardStore.getState().request;
const EDITS = {
  resume: () =>
    useResumeStore.getState().updateOpen((it) => ({ ...it, title: "r2" })),
  letter: () =>
    useLetterStore.getState().updateOpen((it) => ({ ...it, title: "l2" })),
};

/** An edit of each kind, whose save fails. */
async function failSave(kinds: ReadonlyArray<"resume" | "letter">) {
  disk.failing = true;
  for (const kind of kinds) EDITS[kind]();
  await flushOpenDocuments();
}

beforeEach(async () => {
  guard.cancelLeave();
  releaseOpenResume();
  releaseOpenLetter();
  disk.failing = false;
  disk.resumes = new Map([["r", RESUME]]);
  disk.letters = new Map([["l", LETTER]]);
  await useResumeStore.getState().openResume("r");
  await useLetterStore.getState().openLetter("l");
});

afterEach(() => vi.unstubAllGlobals());

const MOVES = [
  ["resume", "a letter", { kind: "letter", id: "l" }],
  ["resume", "another résumé", { kind: "resume", id: "r-2" }],
  ["resume", "a page with no document", undefined],
  ["letter", "a résumé", { kind: "resume", id: "r" }],
  ["letter", "another letter", { kind: "letter", id: "l-2" }],
  ["letter", "a page with no document", undefined],
] as const;

describe("a move away from an open document", () => {
  it.each(MOVES)(
    "asks when the save of the %s failed, on the way to %s",
    async (kind, _name, to) => {
      await failSave([kind]);
      const proceed = vi.fn();
      expect(guard.mustHoldMove(to)).toBe(true);
      await guard.guardSwitch(to, proceed);
      expect(proceed).not.toHaveBeenCalled();
      expect(request()).toMatchObject({ kind: "switch", item: kind });
    },
  );

  it.each(MOVES)(
    "saves the %s first and does not ask, on the way to %s",
    async (kind, _name, to) => {
      EDITS[kind]();
      const proceed = vi.fn();
      await guard.guardSwitch(to, proceed);
      expect(proceed).toHaveBeenCalledOnce();
      expect(request()).toBeNull();
      expect(guard.mustHoldMove(to)).toBe(false);
      const saved = kind === "resume" ? disk.resumes : disk.letters;
      expect([...saved.values()]).toEqual([
        expect.objectContaining({ title: kind === "resume" ? "r2" : "l2" }),
      ]);
    },
  );

  it("does not ask on a move within the same document", async () => {
    await failSave(["letter"]);
    const proceed = vi.fn();
    await guard.guardSwitch({ kind: "letter", id: "l" }, proceed);
    expect(proceed).toHaveBeenCalledOnce();
  });

  it("asks about one document after the other when both are unsaved", async () => {
    await failSave(["resume", "letter"]);
    const proceed = vi.fn();
    await guard.guardSwitch(undefined, proceed);
    expect(request()?.item).toBe("resume");
    await guard.dropAndLeave();
    expect(request()?.item).toBe("letter");
    expect(proceed).not.toHaveBeenCalled();
    disk.failing = false;
    await guard.saveAndLeave();
    expect(proceed).toHaveBeenCalledOnce();
    expect(disk.resumes.get("r")).toMatchObject({ title: "r" });
    expect(disk.letters.get("l")).toMatchObject({ title: "l2" });
  });
});

describe("a reload or a close of the window", () => {
  function unload() {
    const event = new Event("beforeunload", { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  }

  it.each(["resume", "letter"] as const)(
    "warns while the %s is unsaved, and not after the save",
    async (kind) => {
      vi.stubGlobal("window", new EventTarget());
      const stop = guard.registerUnloadWarning();
      expect(unload()).toBe(false);
      await failSave([kind]);
      expect(unload()).toBe(true);
      disk.failing = false;
      EDITS[kind]();
      await flushOpenDocuments();
      expect(unload()).toBe(false);
      await failSave([kind]);
      stop();
      expect(unload()).toBe(false);
    },
  );
});
