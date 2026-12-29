import { A, G, O, pipe, S } from "@mobily/ts-belt";
import {
  createCustomEntry,
  createEmptyEntry,
  type Entry,
  type FieldKey,
  type SectionType,
} from "..";
import type { TemplateId } from "../templates";
import type { PdfLink } from "./links";
import {
  DATE_RANGE_RE,
  findDateRange,
  type SubjectDated,
  stripDateRange,
} from "./parse-entry-split";
import type { Fields } from "./parse-header";
import { BULLET_RE, plain, richFromLines } from "./parse-rich-lines";

interface EntryHeader {
  title?: string;
  subtitle?: string;
  descLines: ReadonlyArray<string>;
}

function isSubtitleLine(line: O.Option<string>): line is string {
  if (O.isNone(line) || BULLET_RE.test(line) || DATE_RANGE_RE.test(line)) {
    return false;
  }
  const stripped = stripDateRange(line);
  const words = pipe(stripped, S.splitByRe(/\s+/), A.length);
  // A long name still reads as a name, not a sentence: a school with its
  // place, "Midwest School of Art and Design, Chicago, IL", or a conference,
  // "Annual Meeting of the Society for Aquatic Sciences".
  return (
    S.isNotEmpty(stripped) &&
    (words <= 7 ||
      (words <= 12 &&
        (hasLocationTail(stripped) || !/[.!?。！？]$/.test(stripped))))
  );
}

function isTitleLine(line: O.Option<string>): line is string {
  return (
    O.isSome(line) &&
    S.isNotEmpty(S.trim(line)) &&
    !BULLET_RE.test(line) &&
    !DATE_RANGE_RE.test(line)
  );
}

// Lanjut templates that print the dates on the subject line, under the title:
// "Senior Software Engineer" over "Acme Corp, San Francisco, CA  Mar 2022".
const DATES_ON_SUBJECT: ReadonlySet<TemplateId> = new Set(["ketat"]);

function hasLocationTail(text: string): boolean {
  return splitSubtitleLocation(text).location !== undefined;
}

export interface EntryLayout {
  /** The PDF's own template prints the dates on the subject line. */
  datesOnSubject: boolean;
  /** The subject can carry a location, which marks the subject line. */
  withLocation: boolean;
}

/** How a dated section's entries lay out, from its keys and the PDF's template. */
export function entryLayout(
  keys: DatedKeys,
  source: TemplateId | undefined,
): EntryLayout {
  return {
    datesOnSubject: source !== undefined && DATES_ON_SUBJECT.has(source),
    withLocation: keys.withLocation,
  };
}

/**
 * Whether a dated line is the subject line under its title: the template
 * prints dates there, or the line ends in a location and the line above does
 * not, as in "Role / Company, City dates".
 */
export function subjectDated(layout: EntryLayout): SubjectDated {
  return (line, above) => {
    const stripped = stripDateRange(line);
    if (S.isEmpty(stripped)) return false;
    // The title above can run long, as a publication's does.
    if (layout.datesOnSubject) return isTitleLine(above);
    if (!isSubtitleLine(above)) return false;
    return (
      layout.withLocation &&
      hasLocationTail(stripped) &&
      !hasLocationTail(S.trim(above))
    );
  };
}

/**
 * Pull the title and subtitle (role/employer, or degree/institution) from an
 * entry. The line carrying the date range is the title; the adjacent short line
 * is the subtitle, whether it sits above or below the date, so both
 * "Role dates / Company" and "Company / Role dates" layouts work. The dated
 * line is the subtitle instead when the PDF's template prints dates there, or
 * when it ends in a location and the line above does not, as in
 * "Role / Company, City dates". Everything else is the description. With no
 * date range, falls back to first-line title, second short line subtitle.
 */
function extractEntryHeader(
  lines: ReadonlyArray<string>,
  layout: EntryLayout,
): EntryHeader {
  const dateIdx = A.getIndexBy(lines, (line) => DATE_RANGE_RE.test(line));
  if (O.isNone(dateIdx)) {
    let i = 0;
    let title: string | undefined;
    while (i < A.length(lines)) {
      const line = A.get(lines, i);
      if (O.isNone(line) || BULLET_RE.test(line)) break;
      const stripped = S.trim(line);
      i += 1;
      if (S.isNotEmpty(stripped)) {
        if (pipe(stripped, S.splitByRe(/\s+/), A.length) <= 10) {
          title = stripped;
        }
        break;
      }
    }
    let subtitle: string | undefined;
    const next = A.get(lines, i);
    if (isSubtitleLine(next)) {
      subtitle = S.trim(next);
      i += 1;
    }
    return { title, subtitle, descLines: A.sliceToEnd(lines, i) };
  }

  const used = new Set<number>([dateIdx]);
  const title = pipe(
    A.get(lines, dateIdx),
    O.map(stripDateRange),
    O.filter(S.isNotEmpty),
    O.toUndefined,
  );
  const before = A.get(lines, dateIdx - 1);
  const after = A.get(lines, dateIdx + 1);
  // A title that wraps pushes its dates onto a line of their own, below it.
  if (title === undefined && isTitleLine(before)) {
    const subtitle = isSubtitleLine(after) ? S.trim(after) : undefined;
    const taken = subtitle === undefined ? 1 : 2;
    return {
      title: S.trim(before),
      subtitle,
      descLines: A.filterWithIndex(
        lines,
        (idx) => idx < dateIdx - 1 || idx > dateIdx + taken - 1,
      ),
    };
  }
  const dated = A.get(lines, dateIdx);
  const datedIsSubject =
    title !== undefined &&
    O.isSome(dated) &&
    O.isSome(before) &&
    subjectDated(layout)(dated, before);
  if (datedIsSubject) {
    return {
      title: S.trim(before),
      subtitle: title,
      descLines: A.filterWithIndex(
        lines,
        (idx) => idx !== dateIdx && idx !== dateIdx - 1,
      ),
    };
  }
  let subtitle: string | undefined;
  if (isSubtitleLine(before)) {
    subtitle = S.trim(before);
    used.add(dateIdx - 1);
  } else if (isSubtitleLine(after)) {
    subtitle = S.trim(after);
    used.add(dateIdx + 1);
  }
  return {
    title,
    subtitle,
    descLines: A.filterWithIndex(lines, (idx) => !used.has(idx)),
  };
}

// Legal-form suffixes that mark a comma tail as part of a company name.
const COMPANY_SUFFIXES = new Set([
  "inc",
  "llc",
  "llp",
  "ltd",
  "corp",
  "co",
  "gmbh",
  "plc",
  "pte",
  "pt",
  "tbk",
  "cv",
  "bv",
  "sa",
  "ag",
  "ab",
]);

const WORKPLACE_WORDS = new Set([
  "remote",
  "hybrid",
  "onsite",
  "on-site",
  "télétravail",
  "hybride",
  "sur site",
  "remoto",
  "en remoto",
  "híbrido",
  "presencial",
  "vor ort",
  "远程",
  "混合办公",
  "现场办公",
]);

// A Chinese place name, alone or with its province after a full-width comma:
// "北京", "乌鲁木齐", "广州，广东".
const CHINESE_PLACE_RE = /^\p{Script=Han}{2,4}(?:，\p{Script=Han}{2,4})*$/u;

// "Co." ends a company name, but "CO" in capitals is Colorado.
function isCompanySuffix(segment: string): boolean {
  const word = pipe(segment, S.toLowerCase, S.replaceByRe(/\./g, ""));
  if (word === "co") return segment !== "CO";
  return COMPANY_SUFFIXES.has(word);
}

// Words of an institution or its part, never of a place: "Unicamp, Instituto
// de Geociências, Campinas, Brasil" ends in a two-part place.
const INSTITUTION_WORDS =
  /\b(?:institute|instituto|institut|department|departamento|departement|faculty|facultad|faculdade|fakultät|faculté|school|escuela|escola|schule|university|universidad|universidade|universität|université|college|laboratory|laboratorio|labor|hospital|klinik|clinic|clínica)\b/iu;

function isLocationSegment(segment: string): boolean {
  return (
    !INSTITUTION_WORDS.test(segment) &&
    /^[\p{Lu}\p{Script=Han}]/u.test(segment) &&
    !/\d/.test(segment) &&
    !S.includes(segment, "&") &&
    pipe(segment, S.splitByRe(/\s+/), A.length) <= 3 &&
    !isCompanySuffix(segment)
  );
}

/**
 * A city alone after the company: one or two words, each capitalized, as in
 * "Studio Elbe, Hamburg" or "Agencia Palermo, Buenos Aires". A part of the
 * company has more words or a small word between them: "Unicamp, Instituto
 * de Geociências".
 */
function isCity(segment: string): boolean {
  const words = S.splitByRe(segment, /\s+/);
  return (
    A.length(words) <= 2 &&
    A.every(words, (word) => G.isString(word) && /^\p{Lu}/u.test(word))
  );
}

/**
 * Split "Acme Corp, San Francisco, CA" into a subject and a location tail.
 * Exports join the company or institution with its location by ", ", but both
 * halves can hold commas themselves, so a tail is only taken when it clearly
 * reads as a place: a multi-part "City, Region[, Country]" tail, a region
 * code, or a workplace word such as Remote. With `takesCity`, a city alone
 * counts too. Anything ambiguous stays in the subject, which is the pre-split
 * behavior.
 */
function splitSubtitleLocation(
  subtitle: string,
  takesCity = false,
): {
  subject: string;
  location?: string;
} {
  const segments = pipe(
    subtitle,
    S.split(","),
    A.map(S.trim),
    A.reject(S.isEmpty),
  );
  const maxTail = Math.min(3, A.length(segments) - 1);
  for (let take = maxTail; take >= 1; take -= 1) {
    const tail = A.sliceToEnd(segments, A.length(segments) - take);
    if (!A.every(tail, isLocationSegment)) continue;
    if (take === 1) {
      const only = A.head(tail);
      if (O.isNone(only)) continue;
      const isWorkplaceWord = WORKPLACE_WORDS.has(S.toLowerCase(only));
      const isRegionCode = /^[A-Z]{2,3}$/.test(only);
      const isChinesePlace = CHINESE_PLACE_RE.test(only);
      const cityAlone = takesCity && isCity(only);
      if (!isWorkplaceWord && !isRegionCode && !isChinesePlace && !cityAlone) {
        continue;
      }
    }
    return {
      subject: pipe(segments, A.take(A.length(segments) - take), A.join(", ")),
      location: A.join(tail, ", "),
    };
  }
  return { subject: subtitle };
}

interface SubtitleTarget {
  key: FieldKey;
  subtitle: string;
  withLocation: boolean;
}

function subtitleFields(target: SubtitleTarget): Fields {
  const { key, subtitle, withLocation } = target;
  if (!withLocation) return { [key]: plain(subtitle) };
  // The subject line is known here, so a city alone after it is its place.
  const { subject, location } = splitSubtitleLocation(subtitle, true);
  if (!location) return { [key]: plain(subject) };
  return { [key]: plain(subject), location: plain(location) };
}

export function plainIfPresent(
  key: FieldKey,
  value: string | undefined,
): Fields {
  if (value === undefined || S.isEmpty(value)) return {};
  return { [key]: plain(value) };
}

function dateFields(lines: ReadonlyArray<string>): Fields {
  const range = findDateRange(lines);
  if (!range) return {};
  return { startDate: plain(range.start), endDate: plain(range.end) };
}

export interface DatedKeys {
  title: FieldKey;
  subject: FieldKey;
  body: FieldKey;
  withLocation: boolean;
  /** The plain line that sits between the heading and the bullets, if the type has one. */
  context?: FieldKey;
}

interface BodySplit {
  context?: string;
  bodyLines: ReadonlyArray<string>;
}

/**
 * Exports print an entry's company context as its own line under the heading,
 * before the bullets. One or two plain lines followed by bullets read as that
 * context. A longer plain paragraph stays the description.
 */
function splitContext(
  key: FieldKey | undefined,
  lines: ReadonlyArray<string>,
): BodySplit {
  if (key === undefined) return { bodyLines: lines };
  const lead = A.takeWhile(lines, (line) => !BULLET_RE.test(line));
  const rest = A.drop(lines, A.length(lead));
  if (A.isEmpty(lead) || A.length(lead) > 2 || A.isEmpty(rest)) {
    return { bodyLines: lines };
  }
  return {
    context: pipe(lead, A.map(S.trim), A.join(" ")),
    bodyLines: rest,
  };
}

function subjectFields(keys: DatedKeys, subtitle: string | undefined): Fields {
  if (subtitle === undefined || S.isEmpty(subtitle)) return {};
  const { subject: key, withLocation } = keys;
  return subtitleFields({ key, subtitle, withLocation });
}

export function datedEntry(
  type: SectionType,
  keys: DatedKeys,
  links: ReadonlyArray<PdfLink> = [],
  source?: TemplateId,
) {
  return (lines: ReadonlyArray<string>): Entry => {
    // A dated custom section is the list variant, laid out like experience.
    const base =
      type === "custom" ? createCustomEntry("list") : createEmptyEntry(type);
    const { title, subtitle, descLines } = extractEntryHeader(
      lines,
      entryLayout(keys, source),
    );
    const { context, bodyLines } = splitContext(keys.context, descLines);
    return {
      ...base,
      fields: {
        ...base.fields,
        ...dateFields(lines),
        ...plainIfPresent(keys.title, title),
        ...subjectFields(keys, subtitle),
        ...(keys.context !== undefined &&
          plainIfPresent(keys.context, context)),
        [keys.body]: richFromLines(bodyLines, links),
      },
    };
  };
}

export function experienceKeys(type: SectionType): DatedKeys {
  if (type === "organizations") {
    return {
      title: "role",
      subject: "organization",
      body: "description",
      withLocation: false,
    };
  }
  const employer = type === "experience" || type === "internship";
  return {
    title: "title",
    subject: "company",
    body: "description",
    withLocation: employer,
    ...(employer && { context: "companyContext" }),
  };
}

export const CUSTOM_LIST_KEYS: DatedKeys = {
  title: "title",
  subject: "subtitle",
  body: "description",
  withLocation: false,
};

export const EDUCATION_KEYS: DatedKeys = {
  title: "degree",
  subject: "institution",
  body: "details",
  withLocation: true,
};
