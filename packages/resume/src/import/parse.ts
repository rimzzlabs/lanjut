import { A, D, F, G, O, pipe, S } from "@mobily/ts-belt";
import { createEmptyResume, type Resume, type ResumeLanguage } from "..";
import type { TemplateId } from "../templates";
import { detectHeading, type HeadingMatch } from "./headings";
import type { PdfLink } from "./links";
import { DATE_RANGE_RE } from "./parse-entry-split";
import { fillHeader, isContactLine } from "./parse-header";
import { BULLET_RE, isLinkLine, type LinkLineRules } from "./parse-rich-lines";
import { type Block, fillBlock, type ParseState } from "./parse-sections";

export interface ParseOptions {
  title: string;
  language: ResumeLanguage;
  templateId: string;
}

export interface ParseResult {
  resume: Resume;
  /** Text the parser could not confidently place into the structured document. */
  leftovers: string[];
}

// --- entry point -----------------------------------------------------------

/**
 * Rejoin soft-wrapped lines. PDF text extraction breaks a paragraph or bullet at
 * every visual line, so a single sentence arrives as several lines. A line is a
 * continuation of the previous one when it does not start a new bullet, heading,
 * dated header, or contact, the previous line did not end a sentence, and it
 * either starts lowercase (an accented letter too, as in French), starts with a
 * number and a percent sign that French sets apart ("40 %"), or completes a
 * hyphenated word split. German starts every noun with a capital, so in a
 * German résumé a capitalized line also continues a bullet that did not end
 * a sentence. Chinese has no lowercase and no space between words, so a
 * Chinese line goes on after a bullet or a full-width line that did not end a
 * sentence, and two Chinese characters join with no space. Merging these
 * keeps a wrapped bullet as one item and stops a fragment being read as a header.
 * Nothing joins a section heading, and a line that is all one link's text, such
 * as a project named "pg-jobs", stands alone.
 */
const WRAPPED_PERCENT_RE = /^\d[\d\s.,]*%/;

// A line that ends in one of these words goes on, whatever the next line
// starts with: "… lewat SQL dan" over "Power BI.".
const JOINING_END_RE =
  /(?:^|\s)(?:and|or|of|the|to|for|with|in|on|by|dan|atau|untuk|dengan|di|ke|dari|yang|y|o|e|de|del|la|el|los|las|en|con|para|por|et|ou|du|des|le|les|und|oder|mit|für|von|der|die|das|den|zu|im|sowie|da|do|dos|no|na|em|com)$/u;

// A Chinese character or full-width punctuation.
const CJK_RE = /[\p{Script=Han}\u3000-\u303f\uff00-\uffef]/u;

// A Chinese paragraph line with this many Chinese characters ran to the
// margin. A skills line or an entry's title holds fewer.
const CHINESE_FULL_LINE = 30;

function chineseLength(line: string): number {
  return pipe(S.match(line, /\p{Script=Han}/gu), O.mapWithDefault(0, A.length));
}

function isChineseWrap(prev: string, line: string): boolean {
  return (
    CJK_RE.test(S.sliceToEnd(prev, -1)) &&
    !DATE_RANGE_RE.test(prev) &&
    (BULLET_RE.test(prev) ||
      (CJK_RE.test(S.slice(line, 0, 1)) &&
        chineseLength(prev) >= CHINESE_FULL_LINE)) &&
    detectHeading(line) === null
  );
}

function wrapJoin(prev: string, line: string): string {
  const closed =
    CJK_RE.test(S.sliceToEnd(prev, -1)) && CJK_RE.test(S.slice(line, 0, 1));
  return closed ? `${prev}${line}` : `${prev} ${line}`;
}

// Section headings only a German résumé uses, which mark its text as German.
const GERMAN_HEADINGS: ReadonlySet<string> = new Set([
  "berufserfahrung",
  "beruflicher werdegang",
  "ausbildung",
  "kenntnisse",
  "sprachen",
  "sprachkenntnisse",
  "praktika",
  "zertifikate",
]);

function isGermanText(lines: ReadonlyArray<string>): boolean {
  return A.some(lines, (line) =>
    GERMAN_HEADINGS.has(pipe(line, S.trim, S.toLowerCase)),
  );
}

// A bullet that wraps goes on in its own font and size, and an entry's title
// below it is set apart: "… lewat" over "SQL dan Power BI.".
function isStyledWrap(
  prev: string,
  above: O.Option<string>,
  line: string,
  styles: Readonly<Record<string, string>>,
): boolean {
  const styleOf = (text: string) =>
    pipe(D.get(styles, text), O.filter(S.isNotEmpty));
  return (
    BULLET_RE.test(prev) &&
    detectHeading(line) === null &&
    O.mapWithDefault(O.flatMap(above, styleOf), false, (own) =>
      O.contains(styleOf(line), own),
    )
  );
}

function reassembleLines(
  rawLines: ReadonlyArray<string>,
  labels: ReadonlySet<string>,
  keepsHyphens: boolean,
  styles: Readonly<Record<string, string>>,
): ReadonlyArray<string> {
  const initial: ReadonlyArray<string> = [];
  const capitalWraps = isGermanText(rawLines);
  const lines = pipe(rawLines, A.map(S.trim), A.reject(S.isEmpty));
  return A.reduceWithIndex(lines, initial, (result, line, idx) => {
    const prev = A.last(result);
    const isContinuation =
      O.isSome(prev) &&
      !BULLET_RE.test(line) &&
      !DATE_RANGE_RE.test(line) &&
      !isContactLine(line) &&
      !isLinkLine(line) &&
      !labels.has(line) &&
      detectHeading(prev) === null &&
      !/[.!?:。！？：]$/.test(prev) &&
      (/^\p{Ll}/u.test(line) ||
        isChineseWrap(prev, line) ||
        (capitalWraps &&
          BULLET_RE.test(prev) &&
          detectHeading(line) === null) ||
        WRAPPED_PERCENT_RE.test(line) ||
        (JOINING_END_RE.test(prev) && detectHeading(line) === null) ||
        (BULLET_RE.test(prev) && /^\d/.test(line)) ||
        isStyledWrap(prev, A.get(lines, idx - 1), line, styles) ||
        /[-–—]$/.test(prev));
    if (!isContinuation) return A.append(result, line);
    const lastIdx = A.length(result) - 1;
    // A word split by hyphenation goes on in lowercase. A capital after the
    // hyphen means the hyphen is part of the text, as in "Bereitschafts-Handbuch".
    // Lanjut's templates never hyphenate, so in their PDFs every hyphen is text.
    if (/[-–—]$/.test(prev) && !keepsHyphens && !/^\p{Lu}/u.test(line)) {
      return A.replaceAt(
        result,
        lastIdx,
        S.replaceByRe(prev, /[-–—]$/, "") + line,
      );
    }
    if (/[-–—]$/.test(prev)) {
      return A.replaceAt(result, lastIdx, prev + line);
    }
    return A.replaceAt(result, lastIdx, wrapJoin(prev, line));
  });
}

interface BlockSplit {
  blocks: ReadonlyArray<Block>;
  seenRecognizedHeading: boolean;
}

// Everything before the first recognized section is the preamble (name,
// contacts, location). A custom (all-caps) heading there is really the name,
// so custom headings are only honored once a recognized section has started.
// A line of contacts or links is never a heading, though a word in it can
// match one: "Portfolio" in "GitHub | Portfolio", "about" in a URL. Nor is a
// capitalized entry: a template can set "PRESIDENT 2016 – 2018" in capitals,
// and a line with a date range, or one that is all one link's text such as a
// certificate name, is an entry rather than a custom section.
function blockHeading(
  line: string,
  seenRecognizedHeading: boolean,
  rules: BlockRules,
): HeadingMatch | null {
  if (S.isEmpty(S.trim(line))) return null;
  if (isContactLine(line) || isLinkLine(line, rules)) return null;
  const heading = detectHeading(line, isHeadingStyled(line, rules));
  // A heading word inside a longer line, as in "Department for Education", is
  // a heading only when the line is set like the document's known headings.
  if (heading?.partial && setApart(line, rules)) return null;
  if (heading?.type !== "custom") return heading;
  if (!seenRecognizedHeading) return null;
  if (DATE_RANGE_RE.test(line) || rules.labels.has(S.trim(line))) return null;
  return heading;
}

function appendLine(line: string) {
  return (block: Block): Block => ({
    ...block,
    lines: A.append(block.lines, line),
  });
}

/**
 * A section does not repeat its own heading, so a line that only contains a
 * heading word of the open section is one of its lines: "Bahasa Jepang" in a
 * languages list, where "bahasa" is the heading word.
 */
function repeatsOpenSection(
  blocks: ReadonlyArray<Block>,
  heading: HeadingMatch,
): boolean {
  if (!heading.partial) return false;
  return O.mapWithDefault(
    A.last(blocks),
    false,
    (block) => block.heading?.type === heading.type,
  );
}

interface BlockRules extends LinkLineRules {
  /** Each line's font and size, by its text. */
  styles: Readonly<Record<string, string>>;
  /** The font and size of the headings the dictionary knows. */
  knownStyle: O.Option<string>;
  /** `knownStyle` when it marks a heading by itself; see `knownHeadingStyle`. */
  headingStyle: O.Option<string>;
}

/** Whether the line's own style is known and differs from the headings'. */
function setApart(line: string, rules: BlockRules): boolean {
  return pipe(
    rules.knownStyle,
    O.mapWithDefault(false, (style) =>
      pipe(
        D.get(rules.styles, S.trim(line)),
        O.filter(S.isNotEmpty),
        O.mapWithDefault(false, (own) => own !== style),
      ),
    ),
  );
}

function isHeadingStyled(line: string, rules: BlockRules): boolean {
  return pipe(
    rules.headingStyle,
    O.mapWithDefault(false, (style) =>
      pipe(
        D.get(rules.styles, S.trim(line)),
        O.mapWithDefault(false, (own) => own === style),
      ),
    ),
  );
}

function mostCommon(values: ReadonlyArray<string>): O.Option<string> {
  return pipe(
    D.toPairs(A.groupBy(values, (value) => value)),
    A.sort((a, b) => A.length(b[1]) - A.length(a[1])),
    A.head,
    O.map(([value]) => String(value)),
  );
}

function sizeOf(style: string): number {
  return Number(O.getWithDefault(A.last(S.split(style, " ")), "0"));
}

function isKnownHeading(line: string): boolean {
  const heading = detectHeading(line);
  return heading !== null && heading.type !== "custom" && !heading.partial;
}

/**
 * The font and size of the lines that the dictionary knows as headings, when
 * it marks a heading by itself. A template sets every heading alike, so a line
 * in that style is a heading too, whatever its words. Only a style larger
 * than the body text counts: a template that sets its headings bold at body
 * size sets other lines that way too. Headings in capitals need no style: an
 * unknown one is in capitals as well.
 */
function knownStyle(
  lines: ReadonlyArray<string>,
  styles: Readonly<Record<string, string>>,
): O.Option<string> {
  return mostCommon(
    A.filterMap(A.filter(lines, isKnownHeading), (line) =>
      pipe(D.get(styles, S.trim(line)), O.filter(S.isNotEmpty)),
    ),
  );
}

function knownHeadingStyle(
  lines: ReadonlyArray<string>,
  styles: Readonly<Record<string, string>>,
): O.Option<string> {
  const styleOf = (line: string) => D.get(styles, S.trim(line));
  const headings = A.filter(lines, isKnownHeading);
  // Chinese has no capitals, so its headings are never "in capitals".
  const inCapitals = A.every(
    headings,
    (line) => /\p{Lu}/u.test(line) && line === S.toUpperCase(line),
  );
  if (A.isEmpty(headings) || inCapitals) return O.None;
  const body = mostCommon(A.filterMap(lines, styleOf));
  return pipe(
    mostCommon(A.filterMap(headings, styleOf)),
    O.filter((style) =>
      O.mapWithDefault(body, false, (common) => sizeOf(style) > sizeOf(common)),
    ),
  );
}

function splitBlocks(
  lines: ReadonlyArray<string>,
  rules: BlockRules,
): ReadonlyArray<Block> {
  const initial: BlockSplit = {
    blocks: [{ heading: null, lines: [] }],
    seenRecognizedHeading: false,
  };
  const split = A.reduce(lines, initial, (acc, line) => {
    const heading = blockHeading(line, acc.seenRecognizedHeading, rules);
    if (heading === null || repeatsOpenSection(acc.blocks, heading)) {
      const lastIdx = A.length(acc.blocks) - 1;
      return {
        ...acc,
        blocks: A.updateAt(acc.blocks, lastIdx, appendLine(line)),
      };
    }
    return {
      blocks: A.append(acc.blocks, { heading, lines: [] }),
      seenRecognizedHeading:
        acc.seenRecognizedHeading || heading.type !== "custom",
    };
  });
  return split.blocks;
}

/**
 * Parse extracted résumé text into a structured document. Conservative by
 * design: fills only high-confidence data (contacts, dates, section text),
 * routes unrecognized headings to custom sections, and returns anything it
 * cannot place as leftovers rather than guessing. `links` are the PDF's own
 * links, which put each address in a link field instead of the text.
 */
export function parseResumeText(
  text: string,
  opts: ParseOptions,
  links: ReadonlyArray<PdfLink> = [],
  source?: TemplateId,
  lineStyles: Readonly<Record<string, string>> = {},
): ParseResult {
  const base: Resume = {
    ...createEmptyResume(opts.title),
    language: opts.language,
    templateId: opts.templateId,
  };
  const labels: ReadonlySet<string> = new Set(
    pipe(
      links,
      A.map((link) => link.label),
      A.reject(S.isEmpty),
    ),
  );
  const lines = reassembleLines(
    pipe(text, S.splitByRe(/\r?\n/), A.filter(G.isString)),
    labels,
    source !== undefined,
    lineStyles,
  );
  const blocks = splitBlocks(lines, {
    labels,
    bareDomains: true,
    styles: lineStyles,
    knownStyle: knownStyle(lines, lineStyles),
    headingStyle: knownHeadingStyle(lines, lineStyles),
  });
  const preamble = pipe(
    A.head(blocks),
    O.filter((block) => block.heading === null),
    O.match(
      (block): ReadonlyArray<string> => block.lines,
      () => [],
    ),
  );
  const header = fillHeader({ resume: base, preamble, allText: text, links });
  const initial: ParseState = {
    resume: header.resume,
    leftovers: header.leftovers,
  };
  const parsed = A.reduce(
    blocks,
    initial,
    fillBlock({ links, headerUrls: header.urls, source }),
  );
  return { resume: parsed.resume, leftovers: F.toMutable(parsed.leftovers) };
}
