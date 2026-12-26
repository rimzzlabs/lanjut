import { type MatchReport, matchPosting } from "@lanjut/resume/match";
import { A, O, pipe } from "@mobily/ts-belt";

const POSTING = `Senior Frontend Engineer

We are looking for a frontend engineer with strong React and TypeScript skills.
- 5+ years of experience with React, TypeScript, and Node.js
- Experience with design systems and accessibility (WCAG)
- Familiar with C++ or C# is a plus
Our design systems team works closely with product.`;

const RESUME = `Frontend engineer. Built design systems in React and TypeScript.
Led an accessibility audit against WCAG 2.1. Wrote Node.js tooling.`;

interface Case {
  label: string;
  posting: string;
  resume: string;
  expect: (report: O.Option<MatchReport>) => string | undefined;
}

function score(report: O.Option<MatchReport>): number {
  return O.mapWithDefault(report, -1, (value) => value.score);
}

function missingKeys(report: O.Option<MatchReport>): ReadonlyArray<string> {
  return O.mapWithDefault(report, [], (value) =>
    A.map(value.missing, (term) => term.key),
  );
}

function matchedKeys(report: O.Option<MatchReport>): ReadonlyArray<string> {
  return O.mapWithDefault(report, [], (value) =>
    A.map(value.matched, (term) => term.key),
  );
}

const CASES: ReadonlyArray<Case> = [
  {
    label: "the same text scores 100",
    posting: POSTING,
    resume: POSTING,
    expect: (report) =>
      score(report) === 100 ? undefined : `scored ${score(report)}`,
  },
  {
    label: "an empty posting gives no score",
    posting: "  \n ",
    resume: RESUME,
    expect: (report) => (O.isNone(report) ? undefined : "gave a score"),
  },
  {
    label: "a posting of stop words only gives no score",
    posting: "We are looking for a strong team player with experience.",
    resume: RESUME,
    expect: (report) => (O.isNone(report) ? undefined : "gave a score"),
  },
  {
    label: "an empty résumé scores 0",
    posting: POSTING,
    resume: "",
    expect: (report) =>
      score(report) === 0 ? undefined : `scored ${score(report)}`,
  },
  {
    label: "symbols and dots stay in a word",
    posting: POSTING,
    resume: RESUME,
    expect: (report) => {
      const missing = missingKeys(report);
      const matched = matchedKeys(report);
      if (!A.includes(matched, "node.js")) return "node.js did not match";
      if (!A.includes(missing, "c++")) return "c++ is not missing";
      if (!A.includes(missing, "c#")) return "c# is not missing";
      return undefined;
    },
  },
  {
    label: "a repeated phrase counts, plurals match",
    posting: POSTING,
    resume: RESUME,
    expect: (report) =>
      A.includes(matchedKeys(report), "design system")
        ? undefined
        : "design system did not match",
  },
  {
    label: "accents and case do not matter",
    posting: "Développeur React, gestion de projet, Développeur",
    resume: "DEVELOPPEUR react",
    expect: (report) =>
      A.includes(matchedKeys(report), "developpeur")
        ? undefined
        : "développeur did not match DEVELOPPEUR",
  },
  {
    label: "the heaviest missing term comes first",
    posting: "Kotlin Kotlin Kotlin Swift",
    resume: "",
    expect: (report) =>
      pipe(missingKeys(report), A.head, O.getWithDefault(""), (first) =>
        first === "kotlin" ? undefined : `first missing is "${first}"`,
      ),
  },
];

export function runMatchChecks(): ReadonlyArray<string> {
  return pipe(
    CASES,
    A.filterMap((item) =>
      pipe(
        item.expect(matchPosting(item.posting, item.resume)),
        O.fromNullable,
        O.map((error) => `match: ${item.label}: ${error}`),
      ),
    ),
  );
}
