import { describe, expect, it } from "vitest";
import { blockStop, isStopKey } from "@/lib/page-text-stops";

describe("blockStop", () => {
  it("goes to the text before or after, with either pair of arrows", () => {
    expect(blockStop({ key: "ArrowRight", count: 4, current: 1 })).toBe(2);
    expect(blockStop({ key: "ArrowDown", count: 4, current: 1 })).toBe(2);
    expect(blockStop({ key: "ArrowLeft", count: 4, current: 1 })).toBe(0);
    expect(blockStop({ key: "ArrowUp", count: 4, current: 1 })).toBe(0);
  });

  it("stays at the first and the last text", () => {
    expect(blockStop({ key: "ArrowLeft", count: 4, current: 0 })).toBe(0);
    expect(blockStop({ key: "ArrowRight", count: 4, current: 3 })).toBe(3);
  });

  it("goes to either end at once", () => {
    expect(blockStop({ key: "End", count: 4, current: 0 })).toBe(3);
    expect(blockStop({ key: "Home", count: 4, current: 3 })).toBe(0);
  });
});

describe("isStopKey", () => {
  it("leaves every other key alone", () => {
    expect(isStopKey("ArrowUp")).toBe(true);
    expect(isStopKey("Enter")).toBe(false);
    expect(isStopKey("a")).toBe(false);
  });
});
