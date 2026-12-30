import { type Resume, SEED_RESUME } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import type { JSONContent } from "@tiptap/core";
import { beforeEach, describe, expect, it, vi } from "vitest";

// The stored letters and résumés, in place of IndexedDB. A write follows the
// revision rule of `writeRevised`, and can be made to fail or to wait.
const disk = vi.hoisted(() => ({
  letters: new Map<string, unknown>(),
  resumes: new Map<string, unknown>(),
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
      if (!disk.resumes.has(value.resumeId)) {
        const { R } = await import("@mobily/ts-belt");
        return R.makeError("deleted");
      }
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
    getResume: async (id: string) => disk.resumes.get(id),
    putResume: async (value: Resume) => {
      const { R } = await import("@mobily/ts-belt");
      const written = { ...value, revision: (value.revision ?? 0) + 1 };
      disk.resumes.set(value.id, written);
      return R.makeOk(written);
    },
    deleteResume: async (id: string) => {
      const letters = ([...disk.letters.values()] as CoverLetter[]).filter(
        (letter) => letter.resumeId === id,
      );
      for (const letter of letters) disk.letters.delete(letter.id);
      disk.resumes.delete(id);
      return letters;
    },
    getActiveProfileId: async () => null,
    setLastOpenedResumeId: async () => undefined,
    putLeftovers: async () => undefined,
  };
});

const { releaseOpenLetter, useLetterStore } = await import(
  "@/lib/store/letter-store"
);
const windows = await import("@/lib/store/letter-store-windows");
const { useLetterSaveStatusStore, useSaveStatusStore } = await import(
  "@/lib/store/save-status-store"
);
const { useResumeStore } = await import("@/lib/store/resume-store");
const { releaseOpenResume } = await import("@/lib/store/resume-store-windows");
const { LETTER_DOCUMENT, letterDocumentStore } = await import(
  "@/lib/store/letter-document"
);
const { editLockKey } = await import("@/lib/edit-lock");
const { useEditLockStore } = await import("@/lib/store/edit-lock-store");

const resume = (id: string): Resume => ({ ...SEED_RESUME, id, revision: 1 });
const stored = (id: string, resumeId = "r"): CoverLetter => ({
  ...createLetter({ resumeId, date: "2026-12-30" }),
  id,
  title: id,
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
  releaseOpenResume();
  useEditLockStore.setState({ statuses: {} });
  disk.letters = new Map(["a", "b"].map((id) => [id, stored(id)]));
  disk.resumes = new Map(["r", "r-2"].map((id) => [id, resume(id)]));
  disk.failing = false;
  disk.gate = Promise.resolve();
  await store().hydrateIndex();
  await store().openLetter("a", "r");
});

describe("the template of a letter", () => {
  const text = () => {
    const open = letterDocumentStore.getState().open;
    return JSON.stringify(open?.body);
  };
  const write = (field: "company" | "body", value: JSONContent | string) =>
    LETTER_DOCUMENT.writeText({
      address:
        field === "body"
          ? { kind: "letter", field }
          : { kind: "recipient", field },
      value,
    });
  const setLanguage = (language: Resume["language"]) =>
    useResumeStore.getState().updateOpen((it) => ({ ...it, language }));

  beforeEach(() => useResumeStore.getState().openResume("r"));

  it("follows the company and the language, and saves no text", async () => {
    write("company", "Northwind");
    expect(text()).toContain("at Northwind.");
    setLanguage("fr");
    expect(text()).toContain("chez Northwind.");
    await store().flush();
    expect(onDisk("a").body).toBeUndefined();
  });

  it("is the person's after an edit, and an undo gives it back", () => {
    write("body", {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text: "Hi" }] }],
    });
    write("company", "Northwind");
    setLanguage("fr");
    expect(text()).toContain("Hi");
    store().undo();
    store().undo();
    expect(store().open?.body).toBeUndefined();
    expect(text()).toContain("[Entreprise]");
  });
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
    expect(store().open?.subject).toBeUndefined();
    expect(store().canUndo).toBe(false);
    store().redo();
    expect(store().open?.subject).toBe("New");
  });

  it("refuses an edit while another window edits its résumé", () => {
    useEditLockStore.setState({
      statuses: { [editLockKey("resume", "r")]: "frozen" },
    });
    setSubject("New");
    expect(store().open?.subject).toBeUndefined();
  });
});

describe("opening another letter", () => {
  it("saves the first one before the second opens", async () => {
    setSubject("New");
    expect(await store().openLetter("b", "r")).toBe("ready");
    expect(onDisk("a").subject).toBe("New");
    expect(store().open?.id).toBe("b");
    expect(store().canUndo).toBe(false);
  });

  it("keeps the first one open when its save fails", async () => {
    disk.failing = true;
    setSubject("New");
    expect(await store().openLetter("b", "r")).toBe("blocked");
    expect(store().open).toMatchObject({ id: "a", subject: "New" });
    expect(status()).toBe("failed");
  });

  it("does not open a letter under another résumé", async () => {
    expect(await store().openLetter("b", "r-2")).toBe("missing");
    expect(store().open).toBeNull();
  });

  it("says that a letter is missing", async () => {
    expect(await store().openLetter("gone", "r")).toBe("missing");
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

describe("the letters of a résumé", () => {
  it("deletes a letter and puts it back", async () => {
    setSubject("New");
    const removed = await store().removeLetter("a");
    expect(disk.letters.has("a")).toBe(false);
    expect(store().open).toBeNull();
    if (removed) await store().restoreLetters([removed]);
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

  it("reports a restore that left a letter out", async () => {
    await store().importLetters([stored("c")]);
    expect(disk.letters.has("c")).toBe(true);
    disk.failing = true;
    await expect(store().importLetters([stored("d")])).rejects.toThrow();
  });
});

describe("a new letter", () => {
  it("starts blank under its résumé", async () => {
    const letter = await store().createLetter({ resumeId: "r" });
    expect(letter).toMatchObject({ resumeId: "r", title: "" });
    expect(store().index.map((entry) => entry.id)).toContain(letter?.id);
    expect(onDisk(letter?.id ?? "")).toBeDefined();
  });

  it("says that it did not land", async () => {
    disk.failing = true;
    expect(await store().createLetter({ resumeId: "r" })).toBeNull();
    disk.failing = false;
    expect(await store().createLetter({ resumeId: "gone" })).toBeNull();
    expect(store().index).toHaveLength(2);
  });

  it("copies the text on screen for another company, and not the job", async () => {
    store().updateOpen((letter) => ({
      ...letter,
      title: "Northwind",
      subject: "Platform engineer at Northwind",
      greeting: "Dear Northwind team",
      recipient: { ...letter.recipient, company: "Northwind" },
      closing: "Warm regards",
    }));
    const source = store().open;
    const copy = await store().duplicateForCompany("a");
    expect(copy).toMatchObject({
      resumeId: "r",
      title: "",
      recipient: { name: "", role: "", company: "", address: "" },
      closing: "Warm regards",
    });
    expect(JSON.stringify(copy)).not.toContain("Northwind");
    expect(store().open).toBe(source);
  });
});

describe("the letter on the look of its résumé", () => {
  const shown = () => letterDocumentStore.getState();
  const editResume = (change: Partial<Resume>) =>
    useResumeStore.getState().updateOpen((open) => ({ ...open, ...change }));

  beforeEach(async () => {
    await useResumeStore.getState().openResume("r");
    await store().openLetter("a", "r");
  });

  it("follows the header, the look, and the language at once", () => {
    const listener = vi.fn();
    const stop = letterDocumentStore.subscribe(listener);
    editResume({
      templateId: "ketat",
      language: "fr",
      header: {
        ...SEED_RESUME.header,
        fields: {
          ...SEED_RESUME.header.fields,
          firstName: { kind: "plain", value: "Ana" },
          lastName: { kind: "plain", value: "Lima" },
        },
      },
    });
    expect(listener).toHaveBeenCalled();
    expect(shown().open).toMatchObject({
      templateId: "ketat",
      language: "fr",
      signature: "Ana Lima",
    });
    expect(shown().open?.greeting).not.toBe("Dear Hiring Manager,");
    // The stored letter holds none of it.
    expect(store().open).toEqual(onDisk("a"));
    stop();
  });

  it("keeps the words of the person when the language changes", () => {
    const address = { kind: "letter", field: "greeting" } as const;
    LETTER_DOCUMENT.writeText({ address, value: "Dear Alex" });
    editResume({ language: "de" });
    expect(shown().open?.greeting).toBe("Dear Alex");
  });

  it("gives the same object until something changes", () => {
    expect(shown()).toBe(shown());
    expect(shown().open).toBe(shown().open);
  });

  it("shows nothing under another résumé", async () => {
    await useResumeStore.getState().openResume("r-2");
    expect(shown().open).toBeNull();
  });
});

describe("deleting a résumé", () => {
  beforeEach(async () => {
    disk.letters.set("other", stored("other", "r-2"));
    await store().hydrateIndex();
    await useResumeStore.getState().openResume("r");
    await store().openLetter("a", "r");
  });

  it("deletes its letters, and the undo brings them all back", async () => {
    setSubject("New");
    const removed = await useResumeStore.getState().removeResume("r");
    expect([...disk.letters.keys()]).toEqual(["other"]);
    expect(store().index.map((entry) => entry.id)).toEqual(["other"]);
    expect(store().open).toBeNull();
    if (removed) await useResumeStore.getState().restoreResume(removed);
    expect(disk.resumes.has("r")).toBe(true);
    expect(onDisk("a").subject).toBe("New");
    expect(onDisk("b").resumeId).toBe("r");
    expect(store().index).toHaveLength(3);
  });

  it("brings back an edit that could not be saved", async () => {
    disk.failing = true;
    setSubject("New");
    await store().flush();
    const removed = await useResumeStore.getState().removeResume("r");
    disk.failing = false;
    if (removed) await useResumeStore.getState().restoreResume(removed);
    expect(onDisk("a").subject).toBe("New");
  });

  it("does not copy the letters with a copy of the résumé", async () => {
    const copy = await useResumeStore.getState().duplicateResume("r", "Copy");
    expect(copy).toBeDefined();
    expect(disk.letters.size).toBe(3);
  });
});
