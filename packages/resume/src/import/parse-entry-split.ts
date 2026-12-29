import { A, G, O, pipe, S } from "@mobily/ts-belt";
import { BULLET_RE, isLinkLine } from "./parse-rich-lines";

// --- sections --------------------------------------------------------------

// Every month word that a résumé prints: the abbreviations each language's
// labels print, and the full names in English, Indonesian, French, Spanish,
// German, and Portuguese, with and without accents.
const MONTH_WORDS: ReadonlyArray<string> = [
  "jan",
  "feb",
  "mar",
  "apr",
  "may",
  "jun",
  "jul",
  "aug",
  "sep",
  "sept",
  "oct",
  "nov",
  "dec",
  "mei",
  "agu",
  "okt",
  "des",
  "janv",
  "f[ée]vr",
  "avr",
  "juil",
  "ao[uû]",
  "d[ée]c",
  "ene",
  "abr",
  "ago",
  "dic",
  "m[äa]r",
  "mrz",
  "dez",
  "fev",
  "set",
  "out",
  "january",
  "february",
  "march",
  "april",
  "june",
  "july",
  "august",
  "september",
  "october",
  "november",
  "december",
  "januari",
  "februari",
  "maret",
  "juni",
  "juli",
  "agustus",
  "oktober",
  "desember",
  "janvier",
  "f[ée]vrier",
  "mars",
  "avril",
  "mai",
  "juin",
  "juillet",
  "ao[uû]t",
  "septembre",
  "octobre",
  "novembre",
  "d[ée]cembre",
  "enero",
  "febrero",
  "marzo",
  "abril",
  "mayo",
  "junio",
  "julio",
  "agosto",
  "septiembre",
  "setiembre",
  "octubre",
  "noviembre",
  "diciembre",
  "januar",
  "februar",
  "m[äa]rz",
  "maerz",
  "dezember",
  "janeiro",
  "fevereiro",
  "mar[çc]o",
  "maio",
  "junho",
  "julho",
  "setembro",
  "outubro",
  "novembro",
  "dezembro",
];
// A month is a whole word, so neither "mantenedora 2020" nor "Packaging
// Design 2023" holds a month.
const MONTH = `(?<!\\p{L})(?:${A.join(MONTH_WORDS, "|")})\\.?(?!\\p{L})`;
// Chinese writes the year first: "2019年8月", "2019年", or "2019.08".
const CHINESE_DATE = "\\d{4}(?:年(?:\\d{1,2}月)?|[./]\\d{1,2}(?!\\d))";
const DATE_TOKEN = `(?:${CHINESE_DATE}|(?:${MONTH}\\s*)?\\d{4})`;
const DATE_END = `(?:${DATE_TOKEN}|presente|present|sekarang|current|now|kini|présent|aujourd'hui|actualidad|actual|heute|aktuell|atual|atualmente|至今|现在|目前)`;
export const DATE_RANGE_RE = new RegExp(
  `(${DATE_TOKEN})\\s*[-–—]{1,2}\\s*(${DATE_END})`,
  "iu",
);

const ONGOING_RE =
  /^(?:present|sekarang|current|now|kini|présent|aujourd'hui|presente|actualidad|actual|heute|aktuell|atual|atualmente|至今|现在|目前)$/iu;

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

const MONTH_NAMES: ReadonlyArray<string> = [
  "Jan",
  "Feb",
  "Mar",
  "Apr",
  "May",
  "Jun",
  "Jul",
  "Aug",
  "Sep",
  "Oct",
  "Nov",
  "Dec",
];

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
  const chinese = /^(\d{4})(?:年(?:(\d{1,2})月)?|[./](\d{1,2}))$/u.exec(
    printed,
  );
  if (chinese) {
    const month = MONTH_NAMES[Number(chinese[2] ?? chinese[3]) - 1];
    return month ? `${month} ${chinese[1]}` : (chinese[1] ?? printed);
  }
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

// A title that wraps pushes its dates onto a line of their own, below it.
function isDateOnly(line: string): boolean {
  return DATE_RANGE_RE.test(line) && S.isEmpty(S.trim(stripDateRange(line)));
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
    if (O.isSome(above) && (isDateOnly(line) || subjectDated(line, above))) {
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

// A Chinese title or employer is short, and Chinese has no spaces to count
// words by: "软件工程师（实习）".
const CHINESE_HEADER_LENGTH = 20;

/** A short, capitalized line or one carrying a date range: a plausible entry
 * header (role, employer, dates) rather than a wrapped description sentence,
 * which starts lowercase. A short line that starts with a Chinese character
 * counts too. */
function looksLikeEntryHeader(line: string): boolean {
  const trimmed = S.trim(line);
  if (isLinkLine(trimmed)) return false;
  return (
    DATE_RANGE_RE.test(trimmed) ||
    (/^[A-Z0-9]/.test(trimmed) &&
      pipe(trimmed, S.splitByRe(/\s+/), A.length) <= 8) ||
    (/^\p{Script=Han}/u.test(trimmed) &&
      S.length(trimmed) <= CHINESE_HEADER_LENGTH)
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
    if (startsEntry && isDateOnly(line)) {
      const above = A.last(acc.current);
      const titled = O.mapWithDefault(
        above,
        false,
        (prev) => !BULLET_RE.test(prev),
      );
      if (titled) {
        const kept = A.take(acc.current, A.length(acc.current) - 1);
        return {
          entries: closeEntry({ ...acc, current: kept }),
          current: A.concat(
            O.mapWithDefault(above, [], (prev) => [prev]),
            [line],
          ),
          seenBullet: false,
        };
      }
    }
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
