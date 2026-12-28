import { A, O, pipe, S } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { SAMPLE_RESUME_LIST } from "../src/samples";

// The handle in a sample's own link: "github.com/rsouza" gives "rsouza".
function handles(url: string): ReadonlyArray<string> {
  return pipe(
    url,
    S.replaceByRe(/^https?:\/\//, ""),
    S.split("/"),
    A.last,
    O.filter((handle) => S.length(handle) >= 5),
    O.mapWithDefault([], (handle) => [handle]),
  );
}

describe("sample résumés", () => {
  it("never hold the link handle of another sample person", () => {
    const clashes = A.flatMap(SAMPLE_RESUME_LIST, (owner) => {
      const own = A.flatMap(owner.header.links ?? [], (link) =>
        handles(link.url),
      );
      return A.flatMap(SAMPLE_RESUME_LIST, (other) => {
        if (other === owner) return [];
        const text = JSON.stringify(other.sections);
        return pipe(
          own,
          A.filter((handle) => S.includes(text, `/${handle}`)),
          A.map((handle) => `${handle} in ${other.title} (${other.language})`),
        );
      });
    });
    expect(clashes).toEqual([]);
  });
});
