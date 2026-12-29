import { createApplication, createProfile, SEED_RESUME } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { beforeEach, describe, expect, it, vi } from "vitest";

// The stored letters, in place of IndexedDB. A write follows the revision
// rule of `writeRevised`, and can be made to fail or to wait.
const disk = vi.hoisted(() => ({
  letters: new Map<string, unknown>(),
  failing: false,
  gate: Promise.resolve() as Promise<void>,
}));

vi.mock("@lanjut/resume/db", async () => {
  const { writeRevised, revisionOf } = await import(
    "@lanjut/resume/db/revision"
  );
  return {
    revisionOf,
    getLetter: async (id: string) => disk.letters.get(id),
    listLetterIndex: async () => ({
      entries: [...disk.letters.values()],
      unreadableCount: 0,
    }),
    putLetter: async (
      value: CoverLetter,
      expected: number | "new" | "replace",
    ) => {
      await disk.gate;
      if (disk.failing) throw new Error("full");
      return writeRevised({
        store: {
          get: async (key: string) => disk.letters.get(key) as CoverLetter,
          put: async (next: CoverLetter) => disk.letters.set(next.id, next),
        },
        done: Promise.resolve(),
        value,
        expected,
      });
    },
    deleteLetter: async (id: string) => disk.letters.delete(id),
  };
});

const { releaseOpenLetter, useLetterStore } = await import(
  "@/lib/store/letter-store"
);
const windows = await import("@/lib/store/letter-store-windows");
const { useLetterSaveStatusStore, useSaveStatusStore } = await import(
  "@/lib/store/save-status-store"
);
const { linkLetter } = await import("@/lib/store/new-letter");
const { useApplicationStore } = await import("@/lib/store/application-store");
const { editLockKey } = await import("@/lib/edit-lock");
const { useEditLockStore } = await import("@/lib/store/edit-lock-store");

const stored = (id: string): CoverLetter => ({
  ...createLetter({
    title: id,
    date: "2026-12-30",
    profile: createProfile("Work", "p-1"),
    language: "en",
    resume: SEED_RESUME,
  }),
  id,
  revision: 1,
});
const store = () => useLetterStore.getState();
const status = () => useLetterSaveStatusStore.getState().status;
const onDisk = (id: string) => disk.letters.get(id) as CoverLetter;
const setSubject = (subject: string) =>
  store().updateOpen((letter) => ({ ...letter, subject }));

beforeEach(async () => {
  vi.useRealTimers();
  releaseOpenLetter();
  useEditLockStore.setState({ statuses: {} });
  disk.letters = new Map(["a", "b"].map((id) => [id, stored(id)]));
  disk.failing = false;
  disk.gate = Promise.resolve();
  await store().hydrateIndex();
  await store().openLetter("a");
});

describe("editing a letter", () => {
  it("saves an edit on its own, on the next revision", async () => {
    setSubject("New");
    expect(status()).toBe("saving");
    await store().flush();
    expect(onDisk("a")).toMatchObject({ subject: "New", revision: 2 });
    expect(status()).toBe("saved");
    expect(useSaveStatusStore.getState().justSaved).toBe(false);
  });

  it("joins fast edits into one undo step, and goes back and forward", () => {
    setSubject("N");
    setSubject("New");
    store().undo();
    expect(store().open?.subject).toBe("");
    expect(store().canUndo).toBe(false);
    store().redo();
    expect(store().open?.subject).toBe("New");
  });

  it("refuses an edit while another window edits the letter", () => {
    useEditLockStore.setState({
      statuses: { [editLockKey("letter", "a")]: "frozen" },
    });
    setSubject("New");
    expect(store().open?.subject).toBe("");
  });
});

describe("opening another letter", () => {
  it("saves the first one before the second opens", async () => {
    setSubject("New");
    expect(await store().openLetter("b")).toBe("ready");
    expect(onDisk("a").subject).toBe("New");
    expect(store().open?.id).toBe("b");
    expect(store().canUndo).toBe(false);
  });

  it("keeps the first one open when its save fails", async () => {
    disk.failing = true;
    setSubject("New");
    expect(await store().openLetter("b")).toBe("blocked");
    expect(store().open).toMatchObject({ id: "a", subject: "New" });
    expect(status()).toBe("failed");
  });

  it("says that a letter is missing", async () => {
    expect(await store().openLetter("gone")).toBe("missing");
    expect(store().openStatus).toBe("missing");
  });
});

describe("another window", () => {
  it("stops a save over its copy, and either copy can win", async () => {
    disk.letters.set("a", { ...stored("a"), subject: "Theirs", revision: 5 });
    setSubject("Mine");
    await store().flush();
    expect(status()).toBe("changed");
    expect(onDisk("a").subject).toBe("Theirs");
    await windows.reloadOpenLetter();
    expect(store().open?.subject).toBe("Theirs");
    expect(status()).toBe("saved");
  });

  it("asks when it deleted the open letter, and can put it back", async () => {
    disk.letters.delete("a");
    setSubject("Mine");
    await store().flush();
    expect(status()).toBe("deleted");
    await windows.restoreOpenLetter();
    expect(onDisk("a").subject).toBe("Mine");
    expect(status()).toBe("saved");
  });

  it("refreshes a letter that waits behind another page", async () => {
    disk.letters.set("a", { ...stored("a"), title: "Renamed", revision: 2 });
    await windows.syncLetterFromDisk("a");
    expect(store().open).toBeNull();
    expect(store().index.find((entry) => entry.id === "a")?.title).toBe(
      "Renamed",
    );
  });
});

describe("the library of letters", () => {
  it("deletes a letter and puts it back", async () => {
    setSubject("New");
    const removed = await store().removeLetter("a");
    expect(disk.letters.has("a")).toBe(false);
    expect(store().open).toBeNull();
    if (removed) await store().restoreLetter(removed);
    expect(onDisk("a").subject).toBe("New");
  });

  it("does not bring a deleted letter back with a write under way", async () => {
    let open: () => void = () => undefined;
    disk.gate = new Promise((resolve) => {
      open = () => resolve();
    });
    setSubject("New");
    const write = store().flush();
    const removal = store().removeLetter("a");
    open();
    await Promise.all([write, removal]);
    expect(disk.letters.has("a")).toBe(false);
  });

  it("puts the old name back when the new one is not saved", async () => {
    disk.failing = true;
    expect(await store().renameLetter("a", "New name")).toBe(false);
    expect(store().open?.title).toBe("a");
    // Nothing is unsaved, so nothing may say so.
    expect(status()).toBe("saved");
    expect(await store().renameLetter("b", "New name")).toBe(false);
  });

  it("moves letters to another profile and keeps their edit time", async () => {
    const before = onDisk("b").updatedAt;
    setSubject("New");
    await store().moveToProfile(["a", "b"], "p-2");
    expect(onDisk("a").profileId).toBe("p-2");
    expect(onDisk("b")).toMatchObject({ profileId: "p-2", updatedAt: before });
    store().undo();
    expect(store().open?.profileId).toBe("p-2");
  });

  it("reports a restore that left a letter out", async () => {
    await store().importLetters([stored("c")]);
    expect(disk.letters.has("c")).toBe(true);
    disk.failing = true;
    await expect(store().importLetters([stored("d")])).rejects.toThrow();
  });
});

describe("the letter of a job", () => {
  const job = { ...createApplication("p-1"), company: "Northwind" };

  it("links the first letter, and keeps it when a second one comes", async () => {
    const save = vi.fn(async () => undefined as never);
    useApplicationStore.setState({ save });
    disk.letters.set("a", stored("a"));
    await useLetterStore.getState().hydrateIndex();

    await linkLetter(job, "a");
    expect(save).toHaveBeenCalledWith(
      expect.objectContaining({ letterId: "a" }),
      0,
    );
    await linkLetter({ ...job, letterId: "a" }, "b");
    expect(save).toHaveBeenCalledTimes(1);
  });

  it("takes a new letter when the linked one was deleted", async () => {
    const save = vi.fn(async () => undefined as never);
    useApplicationStore.setState({ save });
    await useLetterStore.getState().hydrateIndex();

    await linkLetter({ ...job, letterId: "gone" }, "b");
    expect(save).toHaveBeenCalledTimes(1);
  });
});
