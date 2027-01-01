import { A, O, pipe, S } from "@mobily/ts-belt";
import {
  isSampleEntry,
  isSampleLine,
  ownHeaderValue,
  plainOf,
  richLines,
} from "../readiness-sample";
import type { Entry, Resume } from "../types";

/** What the résumé says about the person. An empty text is not known. */
export interface ResumeFacts {
  headline: string;
  jobTitle: string;
  employer: string;
}

const MONTHS: ReadonlyArray<string> = S.split(
  "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec",
  " ",
);

/** The months of a stored date. No date, or "Present", is the newest. */
function monthCount(value: string): number {
  const year = /\d{4}/.exec(value);
  if (!year) return Number.POSITIVE_INFINITY;
  const month = MONTHS.findIndex((name) => S.startsWith(value, name));
  return Number(year[0]) * 12 + Math.max(0, month);
}

/** The order of the page: the last end first, then the last start. */
function byNewest(one: Entry, two: Entry): number {
  const [end, start] = A.map(["endDate", "startDate"], (key) => {
    const first = monthCount(plainOf(one.fields[key]));
    const second = monthCount(plainOf(two.fields[key]));
    return first === second ? 0 : second - first;
  });
  return end || start || 0;
}

/** Whether nothing of an entry is a sample's: not its names, and no line. */
function isOwn(entry: Entry): boolean {
  if (isSampleEntry("experience", entry)) return false;
  return !A.some(Object.values(entry.fields), (field) =>
    A.some(richLines(field), isSampleLine),
  );
}

/** The person's own words in the résumé. The text of a sample never counts. */
export function resumeFacts(resume: Resume): ResumeFacts {
  const job = pipe(
    resume.sections,
    A.filter(
      (section) => section.type === "experience" && section.hidden !== true,
    ),
    A.flatMap((section) => section.entries),
    A.filter(isOwn),
    A.sort(byNewest),
    A.find((entry) => S.isNotEmpty(plainOf(entry.fields.title))),
  );
  const ofJob = (key: string) =>
    O.mapWithDefault(job, "", (entry) => plainOf(entry.fields[key]));
  return {
    headline: ownHeaderValue(resume, "jobTitle"),
    jobTitle: ofJob("title"),
    employer: ofJob("company"),
  };
}
