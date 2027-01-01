/**
 * Writes the texts of the cover letters for the desktop app, and the fixtures
 * of its letter tests, from the web code. Run from the repository root:
 * `bun apps/desktop/scripts/generate-letter-fixtures.ts`.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { markdownToTiptap } from "../../../packages/resume/src/interchange/markdown";
import { letterFileName } from "../../../packages/resume/src/letter/create-letter";
import {
  type CoverLetter,
  letterIndexEntry,
  letterName,
} from "../../../packages/resume/src/letter/letter";
import {
  LETTER_LABELS,
  letterDate,
} from "../../../packages/resume/src/letter/letter-labels";
import { LETTER_TEMPLATES } from "../../../packages/resume/src/letter/letter-template";
import {
  letterContent,
  resolveLetter,
} from "../../../packages/resume/src/letter/resolve-letter";
import {
  countPlaceholders,
  placeholderSpans,
} from "../../../packages/resume/src/letter/template-body";
import { SAMPLE_RESUMES } from "../../../packages/resume/src/samples";
import type {
  Entry,
  Field,
  Resume,
  ResumeLanguage,
} from "../../../packages/resume/src/types";
import { letterNumber } from "../../web/src/lib/letter-number";
import {
  type LetterAddress,
  withLetterText,
} from "../../web/src/lib/page-text-letter";
import { CASES, CORE, writeLines } from "./parity-files";

const LANGUAGES = Object.keys(LETTER_LABELS) as ResumeLanguage[];
const AT = "2026-05-01T00:00:00.000Z";

/** A long date with its day and its year as slots. */
function monthOf(language: ResumeLanguage, month: number): string {
  const format = new Intl.DateTimeFormat(LETTER_LABELS[language].locale, {
    dateStyle: "long",
    timeZone: "UTC",
  });
  return format
    .formatToParts(new Date(Date.UTC(2026, month, 15)))
    .map(({ type, value }) =>
      type === "day" || type === "year" ? `{${type}}` : value,
    )
    .join("");
}

const SLOTS = {
  role: "{role}",
  company: "{company}",
  reason: "{reason}",
  jobTitle: "{jobTitle}",
  employer: "{employer}",
  result: "{result}",
};

const TEXTS = Object.fromEntries(
  LANGUAGES.map((language) => {
    const labels = LETTER_LABELS[language];
    const template = LETTER_TEMPLATES[language];
    return [
      language,
      {
        document: labels.document,
        greeting: labels.greeting,
        closing: labels.closing,
        subject: labels.subject("{role}"),
        hints: labels.hints,
        months: Array.from({ length: 12 }, (_, month) =>
          monthOf(language, month),
        ),
        placeholders: template.placeholders,
        opening: template.opening(SLOTS),
        job: template.job(SLOTS),
        headline: template.headline("{headline}"),
        proof: template.proof(SLOTS),
        close: template.close,
      },
    ];
  }),
);
writeFileSync(
  join(CORE, "assets/letters.json"),
  `${JSON.stringify(TEXTS, null, 2)}\n`,
);

const DAYS = [
  ...Array.from({ length: 366 }, (_, day) =>
    new Date(Date.UTC(2024, 0, day + 1)).toISOString().slice(0, 10),
  ),
  ...["0000-01-01", "0000-02-29", "0001-01-01", "0099-12-31", "0900-03-04"],
  ...["1582-10-10", "1900-02-28", "1900-02-29", "2000-02-29", "9999-12-31"],
  ...["", " ", "2026", "2026-2-3", "2026-02-30", "2026-13-01", "2026-00-10"],
  ...["2026-05-01T00:00:00Z", " 2026-05-01", "2026-05-01\n", "２０２６-05-01"],
];
writeLines(
  "letter-dates",
  DAYS.map((day) => ({
    day,
    printed: LANGUAGES.map((language) => letterDate(language, day)),
  })),
);

const letterOf = (parts: Partial<CoverLetter>): CoverLetter => ({
  id: "letter",
  schemaVersion: 1,
  resumeId: "resume",
  title: "",
  date: "2026-05-01",
  recipient: { name: "", role: "", company: "", address: "" },
  createdAt: AT,
  updatedAt: AT,
  ...parts,
});

const to = (company: string, name = "") => ({
  name,
  role: "",
  company,
  address: "",
});
const words = (language: ResumeLanguage) => {
  const { greeting, closing, subject } = LETTER_LABELS[language];
  return { greeting, closing, subject: subject("Lead") };
};
const LETTERS: ReadonlyArray<CoverLetter> = [
  letterOf({}),
  letterOf({ recipient: to(" Acme Inc. ", "Ada"), subjectRole: "Lead" }),
  letterOf({
    recipient: to("{role} $& $1 .. ..."),
    subjectRole: " {company} ",
  }),
  letterOf({ recipient: to("[Company]"), subjectRole: " " }),
  letterOf({
    title: " Mine ",
    recipient: to("Acme"),
    subject: "",
    greeting: "",
    closing: "",
    signature: "",
    body: markdownToTiptap(""),
  }),
  letterOf({
    subjectRole: "Lead",
    subject: "My subject",
    greeting: " Hello, ",
    closing: "Bye",
    signature: " Me ",
    body: markdownToTiptap(
      "Hi **[Com**pany] and [cargo] [cargo] [other]\n\n- [职位]\n- [role]x[",
    ),
  }),
  // Words that Lanjut would write there, in one language and in another.
  letterOf({ subjectRole: "Lead", ...words("en") }),
  letterOf({ subjectRole: "Lead", ...words("zh") }),
];

const plain = (value: string): Field => ({ kind: "plain", value });
const job = (title: string, startDate: string, endDate: string): Entry => ({
  id: `${title}-${startDate}-${endDate}`,
  fields: {
    title: plain(title),
    company: plain(title ? `${title} Ltd.` : "Nameless"),
    startDate: plain(startDate),
    endDate: plain(endDate),
    description: { kind: "richtext", value: markdownToTiptap("My own text") },
  },
});

/** The sample with the person's own header and jobs in place of its own. */
function owned(
  language: ResumeLanguage,
  jobs: ReadonlyArray<Entry>,
  options: { hidden?: boolean; headline?: string } = {},
): Resume {
  const base = SAMPLE_RESUMES[language];
  return {
    ...base,
    header: {
      ...base.header,
      fields: {
        ...base.header.fields,
        firstName: plain(" Ana "),
        lastName: plain("Lin"),
        email: plain("ana@site.dev"),
        jobTitle: plain(options.headline ?? ""),
      },
    },
    // Only the jobs of a résumé reach a letter.
    sections: base.sections
      .filter((section) => section.type === "experience")
      .map((section) => ({
        ...section,
        hidden: options.hidden ?? false,
        entries: jobs,
      })),
  };
}

const sampleJobs = SAMPLE_RESUMES.en.sections.flatMap((section) =>
  section.type === "experience" ? section.entries : [],
);
const [firstJob] = sampleJobs;
if (!firstJob) throw new Error("the sample has no job");
const OWNED: ReadonlyArray<Resume> = LANGUAGES.flatMap((language) => [
  owned(language, []),
  owned(language, [], { headline: "Nurse {role}. " }),
  owned(language, [job("Hidden", "Jan 2020", "")], { hidden: true }),
  owned(
    language,
    [
      job("Old", "Jan 2010", "Mar 2015"),
      job("", "Jan 2024", "Present"),
      job("Later start", "Feb 2020", "May 2021"),
      job("Same end", "Jan 2020", "May 2021"),
    ],
    { headline: "Nurse" },
  ),
  owned(language, [
    job("Year only", "2020", "2022"),
    job("January", "Jan 2020", "Jan 2022"),
    job("Odd date", "soon", "2022 Dec"),
  ]),
  owned(language, [
    // The sample's own job, one with its text, and one with its names only.
    firstJob,
    {
      ...firstJob,
      fields: { ...firstJob.fields, title: plain("Renamed") },
    },
    job("Mine", "2001", "2002"),
  ]),
]);

type Edit = readonly [LetterAddress, string];
const line = (
  field: Extract<LetterAddress, { kind: "letter" }>["field"],
  value: string,
): Edit => [{ kind: "letter", field }, value];
const EDITS: ReadonlyArray<ReadonlyArray<Edit>> = [
  [],
  [[{ kind: "recipient", field: "address" }, "Berlin"]],
  [line("date", ""), line("subject", "Application for Lead")],
  [line("greeting", "Dear Hiring Manager,"), line("closing", "")],
  [line("signature", "Ana Lin")],
  [line("body", "**Bold** and\n\n1. one")],
];

const resolvedCase = (letter: CoverLetter, resume: Resume) => {
  const resolved = resolveLetter(letter, resume);
  const { subject, greeting, closing, signature, body } = resolved;
  return {
    resolved: { subject, greeting, closing, signature, body },
    placeholders: countPlaceholders(body),
    fileName: letterFileName(resolved),
    edits: EDITS.map((edits) =>
      letterContent(
        edits.reduce(
          (now, [address, value]) =>
            withLetterText(
              now,
              address,
              "field" in address && address.field === "body"
                ? markdownToTiptap(value)
                : value,
            ),
          resolved,
        ),
      ),
    ),
  };
};
writeLines("letter-words", [
  {
    letters: LETTERS,
    names: LETTERS.map((item) => letterName(letterIndexEntry(item)) ?? null),
  },
  ...CASES.map(([name, resume]) => ({
    name,
    cases: LETTERS.slice(0, 2).map((letter) => resolvedCase(letter, resume)),
  })),
  ...OWNED.map((resume) => ({
    resume,
    cases: LETTERS.map((letter) => resolvedCase(letter, resume)),
  })),
]);

const SPANS = [
  "",
  "no [bracket] here",
  "[Company][Company] and [[Company]]",
  "字[公司]👩‍💻[Entreprise]",
  "[company] [Company [Company]",
];
const NAMELESS = ["3", "1", "2", "4"].map((day) =>
  letterIndexEntry(
    letterOf({
      id: `n${day}`,
      title: day === "4" ? "Named" : " ",
      resumeId: "r",
      createdAt: `2026-01-0${day}T00:00:00.000Z`,
    }),
  ),
);
writeLines("letter-rules", [
  {
    spans: SPANS.map((text) => ({
      text,
      found: placeholderSpans(text).map(({ from, to: end }) =>
        text.slice(from, end),
      ),
    })),
    numbers: NAMELESS.map(
      ({ id }) => letterNumber(NAMELESS, { id, resumeId: "r" }) ?? null,
    ),
  },
]);
