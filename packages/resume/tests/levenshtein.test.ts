import { describe, expect, it } from "vitest";
import { levenshteinSubstring } from "../src/levenshtein";

describe("levenshteinSubstring", () => {
  it("gives 0 when the query occurs in the text", () => {
    expect(levenshteinSubstring("eng", "software engineer")).toBe(0);
    expect(levenshteinSubstring("", "anything")).toBe(0);
  });

  it("counts the edits to the closest part of the text", () => {
    expect(levenshteinSubstring("enginer", "software engineer")).toBe(1);
    expect(levenshteinSubstring("abc", "")).toBe(3);
  });
});
