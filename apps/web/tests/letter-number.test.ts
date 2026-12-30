import { createLetter } from "@lanjut/resume/letter/create-letter";
import { letterIndexEntry } from "@lanjut/resume/letter/letter";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { letterNumber } from "@/lib/letter-number";

const letter = (id: string, day: number, changes: object = {}) =>
  letterIndexEntry({
    ...createLetter({ resumeId: "r", date: "2026-12-30" }),
    id,
    createdAt: `2026-12-0${day}T08:00:00.000Z`,
    ...changes,
  });

const numbers = (index: ReadonlyArray<ReturnType<typeof letter>>) =>
  index.map((item) => [item.id, O.toUndefined(letterNumber(index, item))]);

describe("the number of a letter with no name", () => {
  it("counts from the oldest, in whatever order the list shows them", () => {
    const [a, b] = [letter("a", 1), letter("b", 2)];
    expect(numbers([b, a])).toEqual([
      ["b", 2],
      ["a", 1],
    ]);
    expect(numbers([a, b])).toEqual([
      ["a", 1],
      ["b", 2],
    ]);
  });

  it("is not there for the only one of its résumé", () => {
    const index = [
      letter("a", 1),
      letter("named", 2, { title: "Northwind" }),
      letter("other", 3, { resumeId: "r2" }),
    ];
    expect(numbers(index)[0]).toEqual(["a", undefined]);
  });
});
