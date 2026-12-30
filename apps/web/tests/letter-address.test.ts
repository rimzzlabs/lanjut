import { createLetter } from "@lanjut/resume/letter/create-letter";
import { letterIndexEntry } from "@lanjut/resume/letter/letter";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  letterAfter,
  letterOrResumeHref,
  lettersLanding,
} from "@/lib/letter-address";

const letter = (id: string, resumeId = "r") =>
  letterIndexEntry({ ...createLetter({ resumeId, date: "2026-12-30" }), id });

/** Newest first, as the index keeps them, with a letter of another résumé. */
const index = [letter("c"), letter("x", "other"), letter("b"), letter("a")];

describe("the address of the letters of a résumé", () => {
  it("leads to the most recent letter of that résumé", () => {
    expect(lettersLanding(index, "r")).toBe("/workspace/r/letter/c");
    expect(lettersLanding(index, "other")).toBe("/workspace/other/letter/x");
  });

  it("leads to the résumé when it has no letter", () => {
    expect(lettersLanding(index, "none")).toBe("/workspace/none");
  });
});

describe("after the delete of a letter", () => {
  const next = (id: string) =>
    letterOrResumeHref(letterAfter(index, { id, resumeId: "r" }), "r");

  it("shows the letter after it, and never one of another résumé", () => {
    expect(next("c")).toBe("/workspace/r/letter/b");
  });

  it("shows the letter before it when it was the last one", () => {
    expect(next("a")).toBe("/workspace/r/letter/b");
  });

  it("shows the résumé when no letter is left", () => {
    const only = letterAfter([letter("a")], { id: "a", resumeId: "r" });
    expect(O.isNone(only)).toBe(true);
    expect(letterOrResumeHref(only, "r")).toBe("/workspace/r");
  });
});
