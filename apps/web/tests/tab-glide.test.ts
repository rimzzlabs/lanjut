import { describe, expect, it } from "vitest";
import { tabGlides, toMilliseconds } from "@/lib/tab-glide";

describe("tabGlides", () => {
  it("starts each tab where it was on the screen", () => {
    expect(tabGlides({ a: 90, b: 0 }, { a: 104, b: 0 })).toEqual([
      { id: "a", from: -14 },
    ]);
  });

  it("leaves a tab alone that did not move, or that is new", () => {
    expect(tabGlides({ a: 10 }, { a: 10.4, b: 50 })).toEqual([]);
  });

  it("forgets a tab that closed", () => {
    expect(tabGlides({ a: 10, gone: 40 }, { a: 10 })).toEqual([]);
  });
});

describe("toMilliseconds", () => {
  it("reads both units, and gives 0 for no time", () => {
    expect(toMilliseconds(" 200ms")).toBe(200);
    expect(toMilliseconds(".2s")).toBe(200);
    expect(toMilliseconds("")).toBe(0);
  });
});
