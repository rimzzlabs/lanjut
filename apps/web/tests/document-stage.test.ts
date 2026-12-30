import { describe, expect, it } from "vitest";
import { documentStage, editorStage } from "@/lib/document-stage";
import { documentOf, isPageMove, letterHref } from "@/lib/routes";

const switching = {
  id: "b",
  open: { id: "a", status: "ready" },
  shown: true,
} as const;

const NOTHING = { id: undefined, status: "idle" } as const;

describe("documentStage", () => {
  it("holds the résumé on screen while the next one loads", () => {
    expect(documentStage(switching)).toBe("held");
  });

  it("is ready only for the résumé that the address names", () => {
    expect(
      documentStage({ ...switching, open: { id: "b", status: "ready" } }),
    ).toBe("ready");
  });

  it("shows skeletons once the load is slow", () => {
    const open = { id: "a", status: "loading" } as const;
    expect(documentStage({ ...switching, open })).toBe("loading");
  });

  it("does not show the résumé of an earlier visit to the editor", () => {
    expect(documentStage({ ...switching, shown: false })).toBe("loading");
  });

  it("loads when nothing is open yet", () => {
    const first = { ...switching, open: NOTHING, shown: false };
    expect(documentStage(first)).toBe("loading");
  });

  it("holds the desk after the open résumé was dropped or deleted", () => {
    expect(documentStage({ ...switching, open: NOTHING })).toBe("held");
  });

  it("says when a résumé is missing", () => {
    const open = { id: undefined, status: "missing" } as const;
    expect(documentStage({ ...switching, open })).toBe("missing");
  });
});

describe("editorStage", () => {
  const resume = { id: "a", status: "ready" } as const;
  const gone = { id: undefined, status: "missing" } as const;
  const letters = { id: "a", letters: true };
  const at = (letterId?: string) => ({ ...letters, letterId });

  it("follows the letter when the address names one", () => {
    const params = { address: at("l"), resume, shown: true };
    expect(editorStage({ ...params, letter: NOTHING })).toBe("held");
    expect(editorStage({ ...params, letter: gone })).toBe("missing");
    const letter = { id: "l", status: "ready" } as const;
    expect(editorStage({ ...params, letter })).toBe("ready");
  });

  it("keeps the document on screen while a slow letter loads", () => {
    const letter = { id: "k", status: "loading" } as const;
    const params = { address: at("l"), resume, letter };
    expect(editorStage({ ...params, shown: true })).toBe("held");
    expect(editorStage({ ...params, shown: false })).toBe("loading");
  });

  it("waits on the address that names no letter", () => {
    const params = { address: at(), resume, letter: gone };
    expect(editorStage({ ...params, shown: true })).toBe("held");
    expect(editorStage({ ...params, shown: false })).toBe("loading");
    expect(editorStage({ ...params, resume: gone, shown: true })).toBe(
      "missing",
    );
  });

  it("says that a letter of a missing résumé is missing", () => {
    const params = { address: at("l"), resume: gone, letter: NOTHING };
    expect(editorStage({ ...params, shown: true })).toBe("missing");
  });
});

describe("isPageMove", () => {
  it("is false between two résumés", () => {
    expect(isPageMove("/workspace/a", "/workspace/b")).toBe(false);
  });

  it("is true into the editor, out of it, and between other pages", () => {
    expect(isPageMove("/workspace", "/workspace/a")).toBe(true);
    expect(isPageMove("/workspace/a", "/workspace")).toBe(true);
    expect(isPageMove("/tracker", "/template")).toBe(true);
  });

  it("is false for a link to the page on screen", () => {
    expect(isPageMove("/tracker", "/tracker")).toBe(false);
  });

  it("stays in the editor between a résumé, its letters, and each letter", () => {
    expect(isPageMove("/workspace/a", "/workspace/a/letter")).toBe(false);
    expect(isPageMove("/workspace/a/letter", "/workspace/a/letter/l")).toBe(
      false,
    );
    expect(isPageMove("/workspace/a/letter/l", "/workspace/b")).toBe(false);
  });

  it("leaves the page from a letter to the library", () => {
    expect(isPageMove("/workspace/a/letter/l", "/workspace")).toBe(true);
  });
});

describe("documentOf", () => {
  it("names the résumé of an address", () => {
    expect(documentOf("/workspace/a%20b")).toEqual({
      id: "a b",
      letters: false,
      letterId: undefined,
    });
  });

  it("names the letters of a résumé, and one of them", () => {
    expect(documentOf("/workspace/a/letter")).toMatchObject({
      id: "a",
      letters: true,
      letterId: undefined,
    });
    expect(documentOf(letterHref({ id: "l/1", resumeId: "a" }))).toMatchObject({
      id: "a",
      letters: true,
      letterId: "l/1",
    });
  });

  it("names none for the library, another page, or a deeper path", () => {
    expect(documentOf("/workspace")).toBeUndefined();
    expect(documentOf("/tracker")).toBeUndefined();
    expect(documentOf("/workspace/a/other")).toBeUndefined();
    expect(documentOf("/workspace/a/letter/l/x")).toBeUndefined();
  });

  it("keeps an id that is not well encoded", () => {
    expect(documentOf("/workspace/%E0%A4%A")?.id).toBe("%E0%A4%A");
  });
});
