import { A } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { filterResumeIndex } from "../src/search";
import { searchable } from "../src/text";
import type { ResumeIndexEntry } from "../src/types";

const entry = (id: string, title: string): ResumeIndexEntry => ({
  id,
  title,
  updatedAt: "2026-12-30T00:00:00.000Z",
});

describe("the search of the library", () => {
  const index = [
    entry("a", "Untitled résumé"),
    entry("b", "Untitled resume"),
    entry("c", "Teacher"),
  ];
  const found = (query: string) =>
    A.map(filterResumeIndex(index, query), (item) => item.id);

  it("finds a title with or without its accents, in the same order", () => {
    expect(found("resume")).toEqual(["a", "b"]);
    expect(found("Résumé")).toEqual(["a", "b"]);
  });

  it("gives every résumé for an empty search", () => {
    expect(found("  ")).toEqual(["a", "b", "c"]);
  });
});

describe("searchable", () => {
  it("drops the accents and the case, and keeps other scripts", () => {
    expect(searchable("CURRÍCULO Straße 简历")).toBe("curriculo straße 简历");
  });
});
