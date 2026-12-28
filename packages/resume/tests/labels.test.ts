import { A, D, pipe } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { RESUME_LABELS, RESUME_LANGUAGES } from "../src/labels";

describe("résumé languages", () => {
  it("offers every language that has document labels", () => {
    const labelled = pipe(
      RESUME_LABELS,
      D.keys,
      A.sort((a, b) => a.localeCompare(b)),
    );
    const offered = A.sort(RESUME_LANGUAGES, (a, b) => a.localeCompare(b));
    expect(offered).toEqual(labelled);
  });
});
