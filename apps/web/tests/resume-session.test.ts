import { type Resume, SEED_RESUME } from "@lanjut/resume";
import { beforeEach, describe, expect, it, vi } from "vitest";

// The stored résumés, in place of IndexedDB. A write follows the revision
// rule of `writeRevised`, and can be made to fail or to wait.
const disk = vi.hoisted(() => ({
  resumes: new Map<string, unknown>(),
  failing: false,
  gate: Promise.resolve() as Promise<void>,
  reads: Promise.resolve() as Promise<void>,
  writes: [] as string[],
}));

vi.mock("@lanjut/resume/db", async () => {
  const { writeRevised, revisionOf } = await import(
    "@lanjut/resume/db/revision"
  );
  return {
    revisionOf,
    getResume: async (id: string) => {
      await disk.reads;
      return disk.resumes.get(id);
    },
    listResumeIndex: async () => ({
      entries: [...disk.resumes.values()],
      unreadableCount: 0,
    }),
    putResume: async (value: Resume, expected: number | "new" | "replace") => {
      await disk.gate;
      if (disk.failing) throw new Error("full");
      disk.writes.push(value.title);
      return writeRevised({
        store: {
          get: async (key: string) => disk.resumes.get(key) as Resume,
          put: async (next: Resume) => disk.resumes.set(next.id, next),
        },
        done: Promise.resolve(),
        value,
        expected,
      });
    },
    deleteResume: async (id: string) => {
      disk.resumes.delete(id);
      return [];
    },
    getActiveProfileId: async () => null,
    setLastOpenedResumeId: async () => undefined,
    putLeftovers: async () => undefined,
  };
});

const { useResumeStore } = await import("@/lib/store/resume-store");
const { useResumeTabsStore } = await import("@/lib/store/resume-tabs-store");
const { useSaveStatusStore } = await import("@/lib/store/save-status-store");
const { flushOpenResumePersist } = await import("@/lib/store/persistence");
const windows = await import("@/lib/store/resume-store-windows");
const guard = await import("@/lib/store/leave-guard-store");

const changes = await import("@/lib/store/resume-tab-changes");
const code = await import("@/lib/store/editor-code-store");

const stored = (id: string): Resume => ({
  ...SEED_RESUME,
  id,
  title: id,
  revision: 1,
});
const diskTitle = (id: string) => (disk.resumes.get(id) as Resume).title;
const store = () => useResumeStore.getState();
const status = () => useSaveStatusStore.getState().status;
const request = () => guard.useLeaveGuardStore.getState().request;
const indexTitle = (id: string) =>
  store().index.find((entry) => entry.id === id)?.title;

function retitle(title: string) {
  store().updateOpen((resume) => ({ ...resume, title }));
}

beforeEach(async () => {
  guard.cancelLeave();
  windows.releaseOpenResume();
  vi.useRealTimers();
  disk.resumes = new Map(["a", "b"].map((id) => [id, stored(id)]));
  disk.failing = false;
  disk.gate = Promise.resolve();
  disk.reads = Promise.resolve();
  disk.writes = [];
  windows.forgetTab("a");
  windows.forgetTab("b");
  await store().hydrateIndex();
  await store().openResume("a");
});

describe("the confirmation of a save", () => {
  const justSaved = () => useSaveStatusStore.getState().justSaved;

  it("shows after an edit is written, then goes away", async () => {
    vi.useFakeTimers();
    retitle("a2");
    expect([status(), justSaved()]).toEqual(["saving", false]);
    await flushOpenResumePersist();
    expect([status(), justSaved()]).toEqual(["saved", true]);
    vi.advanceTimersByTime(2000);
    expect([status(), justSaved()]).toEqual(["saved", false]);
  });

  it("gives way to the next edit", async () => {
    retitle("a2");
    await flushOpenResumePersist();
    retitle("a3");
    expect([status(), justSaved()]).toEqual(["saving", false]);
  });

  it("does not show for a résumé that only opens, or a save that fails", async () => {
    expect([status(), justSaved()]).toEqual(["saved", false]);
    retitle("a2");
    await store().openResume("b");
    expect([status(), justSaved()]).toEqual(["saved", false]);
    disk.failing = true;
    retitle("b2");
    await flushOpenResumePersist();
    expect([status(), justSaved()]).toEqual(["failed", false]);
  });

  it("does not show when unsaved work is dropped", async () => {
    retitle("a2");
    await windows.discardOpenResume();
    expect([status(), justSaved()]).toEqual(["saved", false]);
  });
});

describe("switching between tabs", () => {
  it("saves the open résumé first and opens one tab each", async () => {
    retitle("a2");
    expect(await store().openResume("b")).toBe("ready");
    expect(diskTitle("a")).toBe("a2");
    await store().openResume("a");
    expect(useResumeTabsStore.getState().ids).toEqual(["a", "b"]);
  });

  it("does not replace a résumé whose save fails", async () => {
    retitle("a2");
    disk.failing = true;
    expect(await store().openResume("b")).toBe("blocked");
    expect(store().open?.title).toBe("a2");
    expect(status()).toBe("failed");
  });

  it("brings the undo steps back with the tab", async () => {
    retitle("a2");
    await store().openResume("b");
    expect(store().canUndo).toBe(false);
    await store().openResume("a");
    store().undo();
    expect(store().open?.title).toBe("a");
  });

  it("drops the undo steps of a tab that closed as the next one opened", async () => {
    retitle("a2");
    await flushOpenResumePersist();
    windows.forgetTab("a");
    await store().openResume("b");
    await store().openResume("a");
    expect(store().open?.title).toBe("a2");
    expect(store().canUndo).toBe(false);
  });

  it("drops the undo steps after another window wrote the résumé", async () => {
    retitle("a2");
    await store().openResume("b");
    disk.resumes.set("a", { ...stored("a"), title: "other", revision: 9 });
    await store().openResume("a");
    expect(store().open?.title).toBe("other");
    expect(store().canUndo).toBe(false);
  });

  it("opens the résumé asked for last, not the slower one", async () => {
    const first = store().openResume("b");
    const second = store().openResume("a");
    expect(await first).toBe("superseded");
    expect(await second).toBe("ready");
    expect(store().open?.id).toBe("a");
    expect(store().openStatus).toBe("ready");
  });

  it("asks when the save does not land, and stays", async () => {
    retitle("a2");
    disk.failing = true;
    const proceed = vi.fn();
    await guard.guardSwitch({ id: "b", letters: false }, proceed);
    expect(proceed).not.toHaveBeenCalled();
    expect(request()?.kind).toBe("switch");
    disk.failing = false;
    await guard.saveAndLeave();
    expect(proceed).toHaveBeenCalledOnce();
    expect(diskTitle("a")).toBe("a2");
  });
});

describe("loading the next résumé", () => {
  let release = () => {};

  beforeEach(() => {
    vi.useFakeTimers();
    disk.reads = new Promise((resolve) => {
      release = resolve;
    });
  });

  it("keeps the résumé before it, and says loading only when it is slow", async () => {
    const opening = store().openResume("b");
    await vi.advanceTimersByTimeAsync(200);
    expect(store().open?.id).toBe("a");
    expect(store().openStatus).toBe("ready");
    await vi.advanceTimersByTimeAsync(200);
    expect(store().open?.id).toBe("a");
    expect(store().openStatus).toBe("loading");
    release();
    expect(await opening).toBe("ready");
    expect(store().open?.id).toBe("b");
    expect(store().openStatus).toBe("ready");
  });

  it("never goes back to loading after a quick load", async () => {
    const opening = store().openResume("b");
    release();
    await opening;
    await vi.advanceTimersByTimeAsync(1000);
    expect(store().openStatus).toBe("ready");
  });

  it("does not report a slow load that the person left", async () => {
    const left = store().openResume("b");
    await vi.advanceTimersByTimeAsync(100);
    await store().openResume("a");
    await vi.advanceTimersByTimeAsync(1000);
    expect(store().openStatus).toBe("ready");
    release();
    expect(await left).toBe("superseded");
    expect(store().open?.id).toBe("a");
  });

  it("gives a late edit to the résumé it was made in", async () => {
    const opening = store().openResume("b");
    await vi.advanceTimersByTimeAsync(10);
    retitle("a2");
    release();
    await opening;
    expect(diskTitle("a")).toBe("a2");
    expect(diskTitle("b")).toBe("b");
    expect(store().open?.title).toBe("b");
  });
});

describe("closing a tab with unsaved work", () => {
  it("closes a saved one at once", async () => {
    const proceed = vi.fn();
    await guard.guardClose(proceed);
    expect(proceed).toHaveBeenCalledOnce();
    expect(request()).toBeNull();
  });

  it("asks, and holds the pending write back", async () => {
    vi.useFakeTimers();
    retitle("a2");
    const proceed = vi.fn();
    await guard.guardClose(proceed);
    await vi.advanceTimersByTimeAsync(2000);
    expect(proceed).not.toHaveBeenCalled();
    expect(disk.writes).toEqual([]);
    guard.cancelLeave();
    await vi.advanceTimersByTimeAsync(2000);
    expect(disk.writes).toEqual(["a2"]);
  });

  it("drops the edits for good, in the library too", async () => {
    retitle("a2");
    expect(indexTitle("a")).toBe("a2");
    await guard.guardClose(vi.fn());
    await guard.dropAndLeave();
    await flushOpenResumePersist();
    expect(disk.writes).toEqual([]);
    expect(indexTitle("a")).toBe("a");
    await store().openResume("a");
    expect(store().open?.title).toBe("a");
    expect(store().canUndo).toBe(false);
  });

  it("shows what a write under way put on disk before the drop", async () => {
    let release = () => {};
    disk.gate = new Promise((resolve) => {
      release = resolve;
    });
    retitle("a2");
    const write = flushOpenResumePersist();
    await Promise.resolve();
    retitle("a3");
    await guard.guardClose(vi.fn());
    const dropped = guard.dropAndLeave();
    release();
    await Promise.all([write, dropped]);
    expect(diskTitle("a")).toBe("a2");
    expect(indexTitle("a")).toBe("a2");
  });

  it("stays open when the save fails, and closes when it lands", async () => {
    retitle("a2");
    disk.failing = true;
    const proceed = vi.fn();
    await guard.guardClose(proceed);
    await guard.saveAndLeave();
    expect(proceed).not.toHaveBeenCalled();
    expect(guard.useLeaveGuardStore.getState().saveFailed).toBe(true);
    disk.failing = false;
    await guard.saveAndLeave();
    expect(proceed).toHaveBeenCalledOnce();
    expect(diskTitle("a")).toBe("a2");
  });
});

describe("the save status", () => {
  it("stays on saving while a later edit waits for its write", async () => {
    let release = () => {};
    disk.gate = new Promise((resolve) => {
      release = resolve;
    });
    retitle("a2");
    const write = flushOpenResumePersist();
    await Promise.resolve();
    retitle("a3");
    release();
    await write;
    expect(status()).toBe("saving");
    await flushOpenResumePersist();
    expect(status()).toBe("saved");
  });
});

describe("a résumé that goes away", () => {
  it("loses its tab when this window deletes it", async () => {
    await store().openResume("b");
    await store().removeResume("a");
    expect(useResumeTabsStore.getState().ids).toEqual(["b"]);
  });

  it("loses its background tab when another window deletes it", async () => {
    await store().openResume("b");
    windows.forgetDeletedResume("a");
    expect(useResumeTabsStore.getState().ids).toEqual(["b"]);
  });

  it("loses its tab when it is gone after a reload", async () => {
    await store().openResume("b");
    disk.resumes.delete("a");
    await store().hydrateIndex();
    expect(useResumeTabsStore.getState().ids).toEqual(["b"]);
  });
});

describe("renaming from a tab", () => {
  it("saves the name of the open résumé and of a background one", async () => {
    expect(await changes.renameTab("a", "New a")).toBe(true);
    expect(await changes.renameTab("b", "New b")).toBe(true);
    expect([diskTitle("a"), diskTitle("b")]).toEqual(["New a", "New b"]);
    expect(store().open?.id).toBe("a");
    expect(indexTitle("b")).toBe("New b");
  });

  it("brings the old name back when the save fails", async () => {
    disk.failing = true;
    expect(await changes.renameTab("a", "New a")).toBe(false);
    expect(await changes.renameTab("b", "New b")).toBe(false);
    expect(store().open?.title).toBe("a");
    expect([indexTitle("a"), indexTitle("b")]).toEqual(["a", "b"]);
    expect(store().canUndo).toBe(false);
    expect(status()).toBe("saved");
  });

  it("keeps earlier unsaved edits when the name does not land", async () => {
    store().updateOpen((resume) => ({ ...resume, language: "fr" }));
    disk.failing = true;
    expect(await changes.renameTab("a", "New a")).toBe(false);
    expect(store().open?.language).toBe("fr");
    expect(store().open?.title).toBe("a");
    expect(status()).toBe("failed");
  });

  it("keeps the text of the code that has an error", async () => {
    const open = store().open as Resume;
    const draft = {
      text: "{",
      format: "json",
      resume: open,
      parsed: null,
      ignored: 0,
      fixedHeading: null,
    } as const;
    code.useEditorCodeStore.getState().setDraft(draft);
    await changes.renameTab("a", "New a");
    const moved = code.useEditorCodeStore.getState().draft;
    expect(moved?.text).toBe("{");
    expect(moved?.resume).toBe(store().open);
    code.useEditorCodeStore.getState().setDraft(null);
  });
});

describe("duplicating from a tab", () => {
  it("copies the latest edits into a tab beside the original", async () => {
    await store().openResume("b");
    await store().openResume("a");
    store().updateOpen((resume) => ({ ...resume, language: "fr" }));
    const copy = await changes.duplicateTab("a", "Copy of a");
    expect(copy?.language).toBe("fr");
    expect(useResumeTabsStore.getState().ids).toEqual(["a", copy?.id, "b"]);
    windows.forgetTab(copy?.id ?? "");
  });

  it("opens no tab when the copy was not saved", async () => {
    disk.failing = true;
    expect(await changes.duplicateTab("a", "Copy of a")).toBeUndefined();
    expect(useResumeTabsStore.getState().ids).toEqual(["a"]);
  });
});

describe("deleting the open résumé", () => {
  it("never writes it back, from a pending save or one under way", async () => {
    let release = () => {};
    disk.gate = new Promise((resolve) => {
      release = resolve;
    });
    retitle("a2");
    const write = flushOpenResumePersist();
    await Promise.resolve();
    retitle("a3");
    const removed = await store().removeResume("a");
    release();
    await write;
    await flushOpenResumePersist();
    expect(disk.resumes.has("a")).toBe(false);
    expect(removed?.resume.title).toBe("a3");
    expect(status()).toBe("saved");
  });
});

describe("waiting for a double click to open its résumé", () => {
  it("goes on once the résumé shows", async () => {
    const shows = changes.whenResumeShows("b");
    await store().openResume("b");
    expect(await shows).toBe(true);
  });

  it("goes on from the page of a missing résumé", async () => {
    await store().openResume("gone");
    expect(store().openStatus).toBe("missing");
    const shows = changes.whenResumeShows("b");
    await store().openResume("b");
    expect(await shows).toBe(true);
  });

  it("stops when unsaved work asks first", async () => {
    retitle("a2");
    disk.failing = true;
    const shows = changes.whenResumeShows("b");
    await guard.guardSwitch({ id: "b", letters: false }, vi.fn());
    expect(await shows).toBe(false);
  });
});
