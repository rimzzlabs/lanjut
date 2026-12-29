import { describe, expect, it } from "vitest";
import { filterResumeIndex } from "../src/search";

const LETTERS = [
  { id: "a", title: "Untitled letter", company: "Northwind", updatedAt: "" },
  { id: "b", title: "Data analyst", company: "Contoso", updatedAt: "" },
];

const ids = (list: ReadonlyArray<{ id: string }>) =>
  list.map((item) => item.id);

describe("filterResumeIndex", () => {
  it("finds an item by the text that the caller names", () => {
    const found = filterResumeIndex(
      LETTERS,
      "northwind",
      (letter) => `${letter.title} ${letter.company}`,
    );
    expect(ids(found)).toEqual(["a"]);
  });

  it("looks at the title when the caller names no text", () => {
    expect(ids(filterResumeIndex(LETTERS, "northwind"))).toEqual([]);
    expect(ids(filterResumeIndex(LETTERS, "analyst"))).toEqual(["b"]);
  });
});
