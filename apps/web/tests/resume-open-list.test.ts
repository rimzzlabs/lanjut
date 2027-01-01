import type { ResumeIndexEntry } from "@lanjut/resume";
import { describe, expect, it } from "vitest";
import { hasUnopened, openList, rowAfterKey } from "@/lib/resume-open-list";

function entry(id: string, day: number, title = id): ResumeIndexEntry {
  const date = String(day).padStart(2, "0");
  return { id, title, updatedAt: `2026-12-${date}T00:00:00.000Z` };
}

const resumes = [entry("old", 1), entry("new", 9), entry("tab", 5)];
const ids = (list: ReturnType<typeof openList>) =>
  list.items.map((item) => item.entry.id);

describe("openList", () => {
  it("offers the résumés with no tab, the last edited first", () => {
    const list = openList({ resumes, tabs: ["tab"], query: "" });
    expect(ids(list)).toEqual(["new", "old"]);
    expect(list.noMatch).toBe(false);
  });

  it("finds a title in any case, an open one too, and marks it", () => {
    const named = [entry("a", 1, "Nurse CV"), entry("b", 2, "Teacher")];
    const list = openList({ resumes: named, tabs: ["a"], query: " nurse " });
    expect(list.items).toEqual([{ entry: named[0], open: true }]);
  });

  it("finds a title with or without its accents", () => {
    const named = [
      entry("a", 1, "Untitled résumé"),
      entry("b", 2, "My resume"),
    ];
    for (const query of ["resume", "Résumé"]) {
      expect(ids(openList({ resumes: named, tabs: [], query }))).toEqual([
        "b",
        "a",
      ]);
    }
  });

  it("says when no title matches the search", () => {
    expect(openList({ resumes, tabs: [], query: "zz" }).noMatch).toBe(true);
    expect(openList({ resumes, tabs: [], query: "old" }).noMatch).toBe(false);
  });

  it("is empty, with nothing to say, once the last one is gone", () => {
    const list = openList({ resumes: [], tabs: ["x"], query: "" });
    expect(list.items).toEqual([]);
    expect(list.noMatch).toBe(false);
  });

  it("has a search only with more than seven to choose from", () => {
    const eight = Array.from({ length: 8 }, (_, i) => entry(`r${i}`, i + 1));
    const search = (tabs: string[], query = "") =>
      openList({ resumes: eight, tabs, query }).searchable;
    expect(search([])).toBe(true);
    expect(search(["r0"])).toBe(false);
    expect(search([], "r1")).toBe(true);
  });
});

describe("hasUnopened", () => {
  it("is true while one saved résumé has no tab", () => {
    expect(hasUnopened(resumes, ["old", "new"])).toBe(true);
  });

  it("is false when all are open, or when none is saved", () => {
    expect(hasUnopened(resumes, ["tab", "new", "old", "other"])).toBe(false);
    expect(hasUnopened([], [])).toBe(false);
  });
});

describe("rowAfterKey", () => {
  it("moves down and up, and around at the ends", () => {
    expect(rowAfterKey("ArrowDown", 0, 3)).toBe(1);
    expect(rowAfterKey("ArrowDown", 2, 3)).toBe(0);
    expect(rowAfterKey("ArrowUp", 0, 3)).toBe(2);
    expect(rowAfterKey("ArrowUp", 2, 3)).toBe(1);
  });

  it("starts at an end when no row has the focus", () => {
    expect(rowAfterKey("ArrowDown", -1, 3)).toBe(0);
    expect(rowAfterKey("ArrowUp", -1, 3)).toBe(2);
  });

  it("leaves the other keys alone", () => {
    expect(rowAfterKey("a", 0, 3)).toBeNull();
    expect(rowAfterKey("ArrowDown", 0, 0)).toBeNull();
  });
});
