import { describe, expect, it } from "vitest";
import { hiddenSides, scrollToShow } from "@/lib/tab-row-scroll";

// Five tabs of 100px with 4px between them, and 10px for the curves at each end.
const row = { row: 536, view: 300 };
const tab = (index: number) => {
  const start = 10 + index * 104;
  return { start, end: start + 100 };
};

describe("scrollToShow", () => {
  it("leaves the row where it is when the tab shows whole", () => {
    expect(scrollToShow({ ...row, ...tab(1), scrolled: 40 })).toBe(40);
  });

  it("goes to the end of the row for the last tab, with its curve", () => {
    expect(scrollToShow({ ...row, ...tab(4), scrolled: 0 })).toBe(236);
  });

  it("goes to the start of the row for the first tab", () => {
    expect(scrollToShow({ ...row, ...tab(0), scrolled: 236 })).toBe(0);
  });

  it("keeps a tab in the middle clear of the fade at either side", () => {
    const { start, end } = tab(2);
    expect(scrollToShow({ ...row, ...tab(2), scrolled: 0 })).toBe(
      end + 36 - row.view,
    );
    expect(scrollToShow({ ...row, ...tab(2), scrolled: 236 })).toBe(start - 26);
  });

  it("follows a strip that got narrower", () => {
    const shown = scrollToShow({ ...row, ...tab(4), scrolled: 236 });
    expect(
      scrollToShow({ ...row, view: 220, ...tab(4), scrolled: shown }),
    ).toBe(316);
  });

  it("stays at 0 when the whole row shows", () => {
    expect(scrollToShow({ row: 300, view: 300, ...tab(1), scrolled: 0 })).toBe(
      0,
    );
  });

  it("centers a tab that has no room for the fades", () => {
    expect(scrollToShow({ ...row, view: 120, ...tab(2), scrolled: 0 })).toBe(
      213,
    );
  });
});

describe("hiddenSides", () => {
  it("says how much of the row is hidden at each side", () => {
    expect(hiddenSides({ ...row, scrolled: 36 })).toEqual({
      before: 36,
      after: 200,
    });
  });

  it("hides nothing at the ends, or for a part of a pixel", () => {
    expect(hiddenSides({ ...row, scrolled: 235.6 }).after).toBe(0);
    expect(hiddenSides({ ...row, scrolled: -8 }).before).toBe(0);
    expect(hiddenSides({ row: 200, view: 200, scrolled: 0 })).toEqual({
      before: 0,
      after: 0,
    });
  });
});
