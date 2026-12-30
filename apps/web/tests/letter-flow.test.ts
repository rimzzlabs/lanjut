import { A } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { flowLetter, type LetterUnit } from "@/lib/letter-flow";

const PAGE = { budget: 100, jump: 20 };

function unit(top: number, height: number): LetterUnit {
  return { top, height, lineHeight: 10 };
}

describe("flowLetter", () => {
  it("keeps a letter that fits on one page as it is", () => {
    const flow = flowLetter({ ...PAGE, units: [unit(0, 40), unit(50, 50)] });
    expect(flow.pages).toBe(1);
    expect(A.map(flow.pushes, (push) => push.before)).toEqual([0, 0]);
  });

  it("starts the next page with a paragraph that crosses the end", () => {
    const flow = flowLetter({
      ...PAGE,
      units: [unit(0, 80), unit(90, 30), unit(130, 10)],
    });
    expect(flow.pages).toBe(2);
    // The second page starts at 120, and what follows moves along.
    expect(A.map(flow.pushes, (push) => push.before)).toEqual([0, 30, 0]);
  });

  it("moves a part whose gap crosses the end of the page", () => {
    const flow = flowLetter({ ...PAGE, units: [unit(0, 95), unit(105, 10)] });
    expect(flow.pushes[1]?.before).toBe(15);
  });

  it("breaks a paragraph longer than a page between two lines", () => {
    const flow = flowLetter({ ...PAGE, units: [unit(0, 45), unit(55, 130)] });
    // Four of its lines fit under the first part, and nine go to page two.
    expect(flow.pushes[1]).toEqual({ before: 0, cuts: [{ at: 40, room: 25 }] });
    expect(flow.pages).toBe(2);
  });

  it("breaks a very long paragraph once for each page end", () => {
    const flow = flowLetter({ ...PAGE, units: [unit(0, 250)] });
    expect(flow.pushes[0]?.cuts).toEqual([
      { at: 100, room: 20 },
      { at: 220, room: 20 },
    ]);
    expect(flow.pages).toBe(3);
  });

  it("starts a long paragraph on the next page when no line fits", () => {
    const flow = flowLetter({ ...PAGE, units: [unit(0, 90), unit(95, 120)] });
    expect(flow.pushes[1]).toEqual({
      before: 25,
      cuts: [{ at: 100, room: 20 }],
    });
    expect(flow.pages).toBe(3);
  });

  it("moves what follows a broken paragraph by the room of the break", () => {
    const flow = flowLetter({
      ...PAGE,
      units: [unit(0, 150), unit(160, 10)],
    });
    expect(flow.pushes[1]?.before).toBe(0);
    expect(flow.pages).toBe(2);
  });

  it("gives an empty letter one page", () => {
    expect(flowLetter({ ...PAGE, units: [] })).toEqual({
      pushes: [],
      pages: 1,
    });
  });
});
