import { A, G, O, pipe, S } from "@mobily/ts-belt";
import { BULLET_RE, isLinkLine } from "./parse-rich-lines";

// --- sections --------------------------------------------------------------

// A month starts a word, so "mantenedora 2020" holds no "ene 2020".
const MONTH =
  "(?<!\\p{L})(?:(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|agu|okt|des|januari|februari|maret|april|mei|juni|juli|agustus|september|oktober|november|desember|ene|abr|ago|dic|dez)[a-z]*|m[äa]rz|fev(?:ereiro)?|mar[çc]o|maio|set(?:embro)?|out(?:ubro)?|(?:janv(?:ier)?|f[ée]vr(?:ier)?|mars|avr(?:il)?|mai|juin|juil(?:let)?|ao[uû]t|sept(?:embre)?|octobre|novembre|d[ée]c(?:embre)?))\\.?";
const DATE_TOKEN = `(?:${MONTH}\\s*)?\\d{4}`;
const DATE_END = `(?:${DATE_TOKEN}|presente|present|sekarang|current|now|kini|présent|aujourd'hui|actualidad|actual|heute|aktuell|atual|atualmente)`;
export const DATE_RANGE_RE = new RegExp(
  `(${DATE_TOKEN})\\s*[-–—]{1,2}\\s*(${DATE_END})`,
  "iu",
);

const ONGOING_RE =
  /^(?:present|sekarang|current|now|kini|présent|aujourd'hui|presente|actualidad|actual|heute|aktuell|atual|atualmente)$/iu;

// The first three letters of an English, Indonesian, French, Spanish, German,
// or Portuguese month, without accents, to the stored English abbreviation. An
// Indonesian résumé prints "Agu 2016" and "Sekarang", a French one "Août 2016"
// and "Présent", a Spanish one "Ago 2016" and "Actualidad", a German one
// "März 2016" and "heute", and a Portuguese one "Set 2016" and "Atual".
const MONTH_ABBR: Record<string, string> = {
  jan: "Jan",
  feb: "Feb",
  mar: "Mar",
  apr: "Apr",
  may: "May",
  mei: "May",
  jun: "Jun",
  jul: "Jul",
  aug: "Aug",
  agu: "Aug",
  sep: "Sep",
  oct: "Oct",
  okt: "Oct",
  nov: "Nov",
  dec: "Dec",
  des: "Dec",
  fev: "Feb",
  avr: "Apr",
  mai: "May",
  aou: "Aug",
  ene: "Jan",
  abr: "Apr",
  ago: "Aug",
  dic: "Dec",
  dez: "Dec",
  set: "Sep",
  out: "Oct",
};

/** French "juin" and "juil" share three letters, so they need a fourth. */
const JUNE_JULY: Record<string, string> = { juin: "Jun", juil: "Jul" };

function monthKey(name: string): string {
  // NFD splits an accent from its letter, so the accent can be dropped.
  return S.replaceByRe(
    S.toLowerCase(name).normalize("NFD"),
    /[\u0300-\u036f]/g,
    "",
  );
}

function storedMonth(name: string): string | undefined {
  const key = monthKey(name);
  return JUNE_JULY[S.slice(key, 0, 4)] ?? MONTH_ABBR[S.slice(key, 0, 3)];
}

/** A printed date in the stored form: "Present", "MMM YYYY", or "YYYY". */
function storedDate(printed: string): string {
  if (ONGOING_RE.test(printed)) return "Present";
  const match = /^(\p{L}+)\.?\s*(\d{4})$/iu.exec(printed);
  if (!match) return printed;
  const month = storedMonth(match[1] ?? "");
  return month ? `${month} ${match[2]}` : printed;
}

export function findDateRange(
  lines: ReadonlyArray<string>,
): { start: string; end: string } | null {
  for (const line of lines) {
    const match = S.match(line, DATE_RANGE_RE);
    if (O.isSome(match)) {
      return {
        start: pipe(A.get(match, 1), O.getWithDefault(""), S.trim, storedDate),
        end: pipe(A.get(match, 2), O.getWithDefault(""), S.trim, storedDate),
      };
    }
  }
  return null;
}

type EntryLines = ReadonlyArray<ReadonlyArray<string>>;

/** Whether a dated line is an entry's subject line, so its title sits above it. */
export type SubjectDated = (line: string, above: string) => boolean;

interface EntrySplit {
  entries: EntryLines;
  current: ReadonlyArray<string>;
}

function closeEntry(split: EntrySplit): EntryLines {
  if (A.isEmpty(split.current)) return split.entries;
  return A.append(split.entries, split.current);
}

function splitEntries(lines: ReadonlyArray<string>): EntryLines {
  const initial: EntrySplit = { entries: [], current: [] };
  const split = A.reduce(lines, initial, (acc, line) => {
    if (S.isNotEmpty(S.trim(line))) {
      return { entries: acc.entries, current: A.append(acc.current, line) };
    }
    return { entries: closeEntry(acc), current: [] };
  });
  return closeEntry(split);
}

/**
 * Split a dated section (experience, education) into entries. When several lines
 * carry a date range, each begins a new entry (the common one-role-per-block
 * layout); otherwise fall back to blank-line boundaries. A dated subject line
 * begins its entry one line up, at the title above it.
 */
function splitDatedEntries(
  lines: ReadonlyArray<string>,
  subjectDated: SubjectDated,
): EntryLines {
  const nonEmpty = A.filter(lines, (line) => S.isNotEmpty(S.trim(line)));
  const dateLines = pipe(
    nonEmpty,
    A.filter((line) => DATE_RANGE_RE.test(line)),
    A.length,
  );
  if (dateLines < 2) return splitEntries(lines);

  const initial: EntrySplit = { entries: [], current: [] };
  const split = A.reduce(nonEmpty, initial, (acc, line) => {
    if (!DATE_RANGE_RE.test(line)) {
      return { entries: acc.entries, current: A.append(acc.current, line) };
    }
    const above = A.last(acc.current);
    if (O.isSome(above) && subjectDated(line, above)) {
      const kept = A.take(acc.current, A.length(acc.current) - 1);
      return {
        entries: closeEntry({ ...acc, current: kept }),
        current: [above, line],
      };
    }
    return { entries: closeEntry(acc), current: [line] };
  });
  return closeEntry(split);
}

/** A short, capitalized line or one carrying a date range: a plausible entry
 * header (role, employer, dates) rather than a wrapped description sentence,
 * which starts lowercase. */
function looksLikeEntryHeader(line: string): boolean {
  const trimmed = S.trim(line);
  if (isLinkLine(trimmed)) return false;
  return (
    DATE_RANGE_RE.test(trimmed) ||
    (/^[A-Z0-9]/.test(trimmed) &&
      pipe(trimmed, S.splitByRe(/\s+/), A.length) <= 8)
  );
}

/**
 * Split an experience or education section into entries. When the block has
 * bullets, a new entry begins at each header-like line that follows bullet
 * content, which handles both "Role / Company / bullets" and the reversed
 * "Company / Role / bullets" layouts without orphaning the company. Falls back
 * to date/blank-line splitting when there are no bullets.
 */
interface ExperienceSplit extends EntrySplit {
  seenBullet: boolean;
}

export function splitExperienceEntries(
  lines: ReadonlyArray<string>,
  subjectDated: SubjectDated = () => false,
): EntryLines {
  const nonEmpty = A.filter(lines, (line) => S.isNotEmpty(S.trim(line)));
  if (!A.some(nonEmpty, (line) => BULLET_RE.test(line))) {
    return splitDatedEntries(nonEmpty, subjectDated);
  }
  const initial: ExperienceSplit = {
    entries: [],
    current: [],
    seenBullet: false,
  };
  const split = A.reduce(nonEmpty, initial, (acc, line) => {
    const isBullet = BULLET_RE.test(line);
    const startsEntry =
      !isBullet &&
      acc.seenBullet &&
      A.isNotEmpty(acc.current) &&
      looksLikeEntryHeader(line);
    if (startsEntry) {
      return { entries: closeEntry(acc), current: [line], seenBullet: false };
    }
    return {
      entries: acc.entries,
      current: A.append(acc.current, line),
      seenBullet: acc.seenBullet || isBullet,
    };
  });
  return closeEntry(split);
}

export function splitItems(lines: ReadonlyArray<string>): readonly string[] {
  return pipe(
    lines,
    A.flatMap(S.splitByRe(/[,;•·|]/)),
    A.filter(G.isString),
    A.map(S.replaceByRe(BULLET_RE, "")),
    A.map(S.trim),
    A.reject(S.isEmpty),
  );
}

export function stripDateRange(line: string): string {
  return pipe(
    line,
    S.replaceByRe(DATE_RANGE_RE, ""),
    S.replaceByRe(/^[\s|,·•–—-]+|[\s|,·•–—-]+$/g, ""),
    S.trim,
  );
}
