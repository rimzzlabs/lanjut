import { describe, expect, it } from "vitest";
import { documentStage } from "@/lib/document-stage";
import { documentOf, isPageMove } from "@/lib/routes";

const switching = {
  id: "b",
  openId: "a",
  openStatus: "ready",
  shown: true,
} as const;

describe("documentStage", () => {
  it("holds the résumé on screen while the next one loads", () => {
    expect(documentStage(switching)).toBe("held");
  });

  it("is ready only for the résumé that the address names", () => {
    expect(documentStage({ ...switching, openId: "b" })).toBe("ready");
  });

  it("shows skeletons once the load is slow", () => {
    expect(documentStage({ ...switching, openStatus: "loading" })).toBe(
      "loading",
    );
  });

  it("does not show the résumé of an earlier visit to the editor", () => {
    expect(documentStage({ ...switching, shown: false })).toBe("loading");
  });

  it("loads when nothing is open yet", () => {
    const first = { ...switching, openId: undefined, shown: false };
    expect(documentStage({ ...first, openStatus: "idle" })).toBe("loading");
  });

  it("holds the desk after the open résumé was dropped or deleted", () => {
    const dropped = { ...switching, openId: undefined };
    expect(documentStage({ ...dropped, openStatus: "idle" })).toBe("held");
  });

  it("says when a résumé is missing", () => {
    const missing = { ...switching, openId: undefined };
    expect(documentStage({ ...missing, openStatus: "missing" })).toBe(
      "missing",
    );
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

  it("does not leave the page between two letters", () => {
    expect(isPageMove("/letter/a", "/letter/b")).toBe(false);
  });

  it("leaves the page from a résumé to a letter with the same id", () => {
    expect(isPageMove("/workspace/a", "/letter/a")).toBe(true);
    expect(isPageMove("/letter", "/workspace")).toBe(true);
  });
});

describe("documentOf", () => {
  it("names the document of an address", () => {
    expect(documentOf("/workspace/a%20b")).toEqual({
      kind: "resume",
      id: "a b",
    });
    expect(documentOf("/letter/a")).toEqual({ kind: "letter", id: "a" });
  });

  it("names none for a list or another page", () => {
    expect(documentOf("/letter")).toBeUndefined();
    expect(documentOf("/workspace")).toBeUndefined();
    expect(documentOf("/tracker")).toBeUndefined();
  });

  it("keeps an id that is not well encoded", () => {
    expect(documentOf("/letter/%E0%A4%A")?.id).toBe("%E0%A4%A");
  });
});
