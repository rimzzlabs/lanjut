import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { CARET_WIDTH_PX, caretBox, caretSide } from "@/lib/page-caret";

const key = (name: string, held: { metaKey?: true; ctrlKey?: true } = {}) => ({
  key: name,
  metaKey: false,
  ctrlKey: false,
  ...held,
});

describe("caretBox", () => {
  it("centers a caret on its place, a little taller than the letters", () => {
    const box = O.getExn(
      caretBox({
        line: { left: 110, top: 200, bottom: 220 },
        fontSize: 10,
        origin: { left: 100, top: 100 },
      }),
    );
    expect(box.height).toBeCloseTo(12);
    expect(box.x + CARET_WIDTH_PX / 2).toBeCloseTo(10);
    expect(box.y + box.height / 2).toBeCloseTo(110);
  });

  it("gives none for a measure that is not usable", () => {
    const line = { left: Number.NaN, top: 0, bottom: 10 };
    const origin = { left: 0, top: 0 };
    expect(O.isNone(caretBox({ line, fontSize: 10, origin }))).toBe(true);
    const good = { ...line, left: 1 };
    expect(O.isNone(caretBox({ line: good, fontSize: 0, origin }))).toBe(true);
  });
});

describe("caretSide", () => {
  it("stays on the line for a key that goes to its end", () => {
    expect(caretSide(key("End"))).toBe(-1);
    expect(caretSide(key("ArrowRight", { metaKey: true }))).toBe(-1);
    expect(caretSide(key("e", { ctrlKey: true }))).toBe(-1);
  });

  it("goes to the next line for every other key", () => {
    expect(caretSide(key("ArrowRight"))).toBe(1);
    expect(caretSide(key("e"))).toBe(1);
  });
});
