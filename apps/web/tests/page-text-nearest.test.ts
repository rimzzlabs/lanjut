import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { nearestLine, type TextLine } from "../src/lib/page-text-nearest";

/** A line of 16px at a height, from one side to another. */
function line(text: string, left: number, right: number, top: number) {
  return { text, left, right, top, bottom: top + 16 };
}

function textAt(
  x: number,
  y: number,
  lines: ReadonlyArray<TextLine<string>>,
): string | undefined {
  return O.toUndefined(
    O.map(nearestLine({ x, y }, lines), (near) => near.text),
  );
}

describe("nearestLine", () => {
  const ENTRY = [
    line("role", 40, 200, 100),
    line("company", 40, 120, 120),
    line("location", 130, 220, 120),
    line("description", 40, 700, 140),
  ];

  it("goes to the end of a line from its right, and to the start from its left", () => {
    expect(nearestLine({ x: 500, y: 108 }, ENTRY)).toEqual(
      O.Some({ text: "role", at: { x: 199.5, y: 108 } }),
    );
    expect(nearestLine({ x: 5, y: 105 }, ENTRY)).toEqual(
      O.Some({ text: "role", at: { x: 40.5, y: 108 } }),
    );
  });

  it("keeps the horizontal place of a click between two entries", () => {
    const lines = [...ENTRY, line("next role", 40, 300, 200)];
    expect(nearestLine({ x: 150, y: 190 }, lines)).toEqual(
      O.Some({ text: "next role", at: { x: 150, y: 208 } }),
    );
    expect(textAt(150, 165, lines)).toBe("description");
  });

  it("takes the closer of two texts on one line", () => {
    expect(textAt(123, 128, ENTRY)).toBe("company");
    expect(textAt(128, 128, ENTRY)).toBe("location");
    expect(textAt(600, 128, ENTRY)).toBe("location");
  });

  it("stays on the line at the height, also when another line is closer to the side", () => {
    expect(textAt(690, 108, ENTRY)).toBe("role");
  });

  it("stays in the row of two columns", () => {
    const skills = [
      line("Go", 40, 60, 100),
      line("Rust", 400, 440, 100),
      line("SQL", 40, 70, 120),
    ];
    expect(textAt(100, 105, skills)).toBe("Go");
    expect(textAt(380, 105, skills)).toBe("Rust");
    expect(textAt(380, 125, skills)).toBe("SQL");
  });

  it("reads two sides with letters of another size as one row", () => {
    const header = [
      { text: "name", left: 40, right: 300, top: 40, bottom: 80 },
      line("city", 600, 700, 58),
    ];
    expect(textAt(590, 45, header)).toBe("city");
    expect(textAt(310, 66, header)).toBe("name");
  });

  it("takes the first line from above and the last line from below", () => {
    expect(textAt(60, 0, ENTRY)).toBe("role");
    expect(textAt(60, 1000, ENTRY)).toBe("description");
  });

  it("chooses by the middle where tight lines overlap", () => {
    const tight = [
      { text: "one", left: 40, right: 100, top: 100, bottom: 120 },
      { text: "two", left: 40, right: 400, top: 116, bottom: 136 },
    ];
    expect(textAt(300, 117, tight)).toBe("one");
    expect(textAt(300, 119, tight)).toBe("two");
  });

  it("finds an empty placeholder, and a line with no width", () => {
    const lines = [line("Job title", 300, 360, 60), line("empty", 40, 40, 90)];
    expect(textAt(10, 65, lines)).toBe("Job title");
    expect(nearestLine({ x: 10, y: 95 }, lines)).toEqual(
      O.Some({ text: "empty", at: { x: 40, y: 98 } }),
    );
  });

  it("finds nothing on a page with no text", () => {
    expect(nearestLine({ x: 1, y: 1 }, [])).toEqual(O.None);
  });
});
