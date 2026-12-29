import { describe, expect, it } from "vitest";
import { keepTabInRow, tabUnderDrag } from "@/lib/tab-drag";

describe("keepTabInRow", () => {
  // The row starts at 100 on the screen, and 300 of it shows.
  const whole = { view: 300, row: 300, scrolled: 0 };
  const tab = { start: 150, end: 250 };
  const move = (x: number, row = whole, at = tab) =>
    keepTabInRow({ x, tab: at, rowStart: 100, row });

  it("follows the pointer inside the row", () => {
    expect(move(20)).toBe(20);
    expect(move(-20)).toBe(-20);
  });

  it("stops at both ends, with room for the curves", () => {
    expect(move(-500)).toBe(-40);
    expect(move(500)).toBe(140);
  });

  it("stays clear of the fades and the + where the row goes on", () => {
    const long = { view: 300, row: 900, scrolled: 200 };
    expect(move(-500, long)).toBe(-24);
    expect(move(500, long)).toBe(114);
  });

  it("does not move a cut tab when the drag starts", () => {
    const long = { view: 300, row: 900, scrolled: 200 };
    expect(move(0, long, { start: 80, end: 180 })).toBe(0);
    expect(move(0, long, { start: 350, end: 450 })).toBe(0);
  });
});

describe("tabUnderDrag", () => {
  const tabs = [
    { id: "c", start: 304, end: 364 },
    { id: "a", start: 0, end: 200 },
    { id: "b", start: 204, end: 300 },
  ];

  it("keeps the place until an edge passes the middle of a tab", () => {
    expect(tabUnderDrag(tabs, "a", { start: 50, end: 250 })).toBe("a");
    expect(tabUnderDrag(tabs, "a", { start: 60, end: 260 })).toBe("b");
    expect(tabUnderDrag(tabs, "c", { start: 260, end: 320 })).toBe("c");
    expect(tabUnderDrag(tabs, "c", { start: 240, end: 300 })).toBe("b");
  });

  it("takes a wide tab past a narrow one at the end of the row", () => {
    expect(tabUnderDrag(tabs, "a", { start: 164, end: 364 })).toBe("c");
  });

  it("goes to the first place over several tabs", () => {
    expect(tabUnderDrag(tabs, "c", { start: 10, end: 70 })).toBe("a");
  });

  it("finds nothing for a tab that closed during the drag", () => {
    expect(tabUnderDrag(tabs, "gone", { start: 0, end: 90 })).toBeUndefined();
  });
});
