import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { matchPosting } from "../src/match";

function reportOf(posting: string, resume: string) {
  return O.getExn(matchPosting(posting, resume));
}

describe("matchPosting", () => {
  it("gives no score for a posting with no words", () => {
    expect(matchPosting("", "TypeScript")).toEqual(O.None);
    expect(matchPosting("the and of", "TypeScript")).toEqual(O.None);
  });

  it("scores 100 when the résumé holds every term", () => {
    const report = reportOf(
      "TypeScript React",
      "I write TypeScript and React.",
    );
    expect(report.score).toBe(100);
    expect(report.missing).toEqual([]);
  });

  it("lists the missing terms, heaviest first", () => {
    const report = reportOf(
      "Kubernetes, then Terraform. Kubernetes and TypeScript. Kubernetes.",
      "TypeScript",
    );
    expect(report.missing.map((term) => term.label)).toEqual([
      "kubernetes",
      "terraform",
    ]);
    expect(report.missing[0]?.weight).toBe(3);
    expect(report.score).toBe(20);
  });

  it("compares words without their plural s", () => {
    expect(reportOf("Databases", "database").score).toBe(100);
  });

  it("keeps c++, c#, and node.js as words", () => {
    const report = reportOf("C++ C# Node.js", "c++ c# node.js");
    expect(report.score).toBe(100);
  });
});
