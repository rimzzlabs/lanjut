import type { Entry, Field, Resume, Section } from "@lanjut/resume";
import { FIELD_SAMPLES } from "@lanjut/resume/field-samples";
import { headerLinks } from "@lanjut/resume/header-links";
import { importResumeFromPdf } from "@lanjut/resume/import";
import { SAMPLE_RESUMES } from "@lanjut/resume/samples";
import { TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { A, D, G, O, pipe, S } from "@mobily/ts-belt";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import {
  loadTakumiRenderer,
  type TakumiRenderer,
} from "./load-takumi-renderer";

// Fields a template's PDF does not print, so no import can bring them back.
// Awal prints a project's name without its link.
const NOT_PRINTED: Partial<Record<TemplateId, ReadonlyArray<string>>> = {
  awal: ["projects.website"],
};

type FieldTexts = Record<string, string>;

const CJK = "[\\p{Script=Han}\\u3000-\\u303f\\uff00-\\uffef]";

function richText(node: unknown): string {
  if (!G.isObject(node)) return "";
  const { text, content } = node as { text?: unknown; content?: unknown };
  const children = G.isArray(content)
    ? pipe(content, A.map(richText), A.join(""))
    : "";
  if (G.isString(text)) return `${text}${children}`;
  return `${children} `;
}

// Lower case, because templates set some text in capitals and a PDF keeps
// only the capitals. Addresses compare without their scheme.
function comparable(field: Field | undefined): string {
  if (field === undefined) return "";
  const text = field.kind === "plain" ? field.value : richText(field.value);
  return pipe(
    text,
    S.replaceByRe(/https?:\/\//g, ""),
    S.replaceByRe(/\/(?=\s|$)/g, ""),
    S.replaceByRe(/\s+/g, " "),
    // Chinese sets paragraphs apart with no space between characters.
    S.replaceByRe(new RegExp(`(?<=${CJK}) (?=${CJK})`, "gu"), ""),
    S.trim,
    S.toLowerCase,
  );
}

function textsOf(fields: Record<string, Field>): FieldTexts {
  return pipe(
    D.toPairs(fields),
    A.map(([key, field]) => [key, comparable(field)] as const),
    A.filter(([, text]) => S.isNotEmpty(text)),
    D.fromPairs,
  );
}

function agreement(expected: FieldTexts, actual: FieldTexts): number {
  return pipe(
    D.toPairs(expected),
    A.filter(([key, text]) => actual[key] === text),
    A.length,
  );
}

interface Matching {
  used: ReadonlyArray<number>;
  errors: ReadonlyArray<string>;
}

interface SectionCheck {
  type: string;
  expected: ReadonlyArray<Entry>;
  actual: ReadonlyArray<Entry>;
  skip: ReadonlyArray<string>;
  label: string;
}

/**
 * Each expected entry against the imported entry that agrees with it most.
 * The PDF lists entries by date, which need not be the order they are stored
 * in.
 */
function sectionErrors(check: SectionCheck): ReadonlyArray<string> {
  const actual = A.map(check.actual, (entry) => textsOf(entry.fields));
  return A.reduce(
    check.expected,
    { used: [], errors: [] } as Matching,
    (acc, entry): Matching => {
      const expected = textsOf(entry.fields);
      const best = pipe(
        actual,
        A.mapWithIndex((index, texts) => ({
          index,
          score: agreement(expected, texts),
        })),
        A.reject(({ index }) => A.includes(acc.used, index)),
        A.sort((a, b) => b.score - a.score),
        A.head,
      );
      const matched = O.mapWithDefault(best, {} as FieldTexts, ({ index }) =>
        O.getWithDefault(A.get(actual, index), {} as FieldTexts),
      );
      const errors = pipe(
        D.toPairs(expected),
        A.reject(([key]) => A.includes(check.skip, `${check.type}.${key}`)),
        A.filter(([key, text]) => matched[key] !== text),
        A.map(
          ([key, text]) =>
            `${check.label}: ${check.type}.${key} "${S.slice(text, 0, 60)}" came back as "${S.slice(matched[key] ?? "", 0, 60)}"`,
        ),
      );
      return {
        used: O.mapWithDefault(best, acc.used, ({ index }) =>
          A.append(acc.used, index),
        ),
        errors: A.concat(acc.errors, errors),
      };
    },
  ).errors;
}

function headerErrors(
  expected: Resume,
  actual: Resume,
  label: string,
): ReadonlyArray<string> {
  const want = textsOf(expected.header.fields);
  const got = textsOf(actual.header.fields);
  const fieldErrors = pipe(
    D.toPairs(want),
    A.filter(([key, text]) => got[key] !== text),
    A.map(
      ([key, text]) =>
        `${label}: header.${key} "${text}" came back as "${got[key] ?? ""}"`,
    ),
  );
  return A.concat(fieldErrors, linkErrors(expected, actual, label));
}

// The PDF prints each address with its scheme, so the check compares the
// address without it.
function linkKeys(resume: Resume): ReadonlyArray<string> {
  return A.map(
    headerLinks(resume.header),
    (link) =>
      `${link.platform} ${S.replaceByRe(S.trim(link.url), /^https?:\/\//i, "")}`,
  );
}

function linkErrors(
  expected: Resume,
  actual: Resume,
  label: string,
): ReadonlyArray<string> {
  const want = A.join(linkKeys(expected), " | ");
  const got = A.join(linkKeys(actual), " | ");
  if (want === got) return [];
  return [`${label}: header links "${want}" came back as "${got}"`];
}

// A résumé holds one section of each type, except custom sections, which go
// by their title. Templates may print a heading in capitals.
function sameSection(expected: Section, actual: Section): boolean {
  if (expected.type !== actual.type) return false;
  if (expected.type !== "custom") return true;
  return S.toLowerCase(expected.title) === S.toLowerCase(actual.title);
}

async function importErrors(
  takumi: TakumiRenderer,
  template: TemplateId,
  sample: Resume,
): Promise<ReadonlyArray<string>> {
  const label = `IMPORT round trip (${template}, ${sample.language})`;
  const pdf = await takumi.render({
    preview: resumeToPreview(sample),
    template,
    readFile: takumi.readFontFile,
  });
  const result = await importResumeFromPdf(pdf, {
    title: sample.title,
    language: sample.language,
    templateId: template,
  });
  if (!result.ok) return [`${label}: the import failed (${result.reason})`];
  const skip = NOT_PRINTED[template] ?? [];
  const errors = A.concat(
    headerErrors(sample, result.resume, label),
    A.flatMap(sample.sections, (section) =>
      sectionErrors({
        type: section.type,
        expected: section.entries,
        actual: pipe(
          result.resume.sections,
          A.find((other) => sameSection(section, other)),
          O.mapWithDefault(
            [] as ReadonlyArray<Entry>,
            (other) => other.entries,
          ),
        ),
        skip,
        label,
      }),
    ),
  );
  return errors;
}

async function roundTrip(
  takumi: TakumiRenderer,
  template: TemplateId,
  sample: Resume,
): Promise<ReadonlyArray<string>> {
  const errors = await importErrors(takumi, template, sample);
  const label = `IMPORT round trip (${template}, ${sample.language})`;
  console.log(
    `${label}: ${A.isEmpty(errors) ? "every printed field comes back" : "FAILED"}`,
  );
  return errors;
}

/**
 * Exports each language's first sample résumé with every template, imports each PDF, and
 * compares every field the template prints. Text formatting such as bold is
 * not compared: a PDF's text layer does not carry it.
 */
// The PDFs of the other fields' samples that must import whole. The importer
// still misses a few of their sections, so this counts instead of failing on
// each gap. Raise it when the count goes up. Never lower it.
const FIELD_IMPORT_FLOOR = 893;

const FIELD_SAMPLE_LIST: ReadonlyArray<Resume> = pipe(
  D.toPairs(FIELD_SAMPLES),
  A.reject(([field]) => field === "software"),
  A.flatMap(([, samples]) => D.values(samples)),
);

async function fieldImportFailure(
  takumi: TakumiRenderer,
): Promise<ReadonlyArray<string>> {
  const results = await Promise.all(
    A.flatMap(TEMPLATES, (summary) =>
      A.map(FIELD_SAMPLE_LIST, (sample) =>
        importErrors(takumi, summary.id, sample),
      ),
    ),
  );
  const whole = pipe(results, A.filter(A.isEmpty), A.length);
  const total = A.length(results);
  console.log(`IMPORT field samples: ${whole} of ${total} PDFs import whole`);
  if (whole >= FIELD_IMPORT_FLOOR) return [];
  return [
    `IMPORT field samples: ${whole} of ${total} PDFs import whole, below the floor of ${FIELD_IMPORT_FLOOR}`,
  ];
}

export async function runImportChecks(): Promise<ReadonlyArray<string>> {
  const takumi = await loadTakumiRenderer();
  try {
    const errors = await Promise.all(
      A.flatMap(TEMPLATES, (summary) =>
        A.map(D.values(SAMPLE_RESUMES), (sample) =>
          roundTrip(takumi, summary.id, sample),
        ),
      ),
    );
    return A.concat(A.flat(errors), await fieldImportFailure(takumi));
  } finally {
    await takumi.close();
  }
}
