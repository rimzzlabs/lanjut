import { A, pipe, S } from "@mobily/ts-belt";

/** A run of text with one look. */
export interface Segment {
  bold: boolean;
  italic: boolean;
  underline: boolean;
  chunks: ReadonlyArray<Chunk>;
}

/** Plain words, or a piece that GitHub must show as it is, in a code span. */
export interface Chunk {
  text: string;
  code: boolean;
}

/**
 * Text that GitHub turns into a link, a notification, an emoji, or a formula
 * after it has read the Markdown. A backslash does not stop that, and a code
 * span does. The list is wide on purpose: a match only changes the font.
 */
const LIVE_TEXT =
  /[@#$]|:\/\/|www\.|(?:mailto|xmpp):|gh-\d|ghsa-|cve-\d|:[a-z+-][\w+-]*:|\.[a-z]{2,}\/|(?<![\p{L}\p{N}])[0-9a-f]{7,}(?![\p{L}\p{N}])/iu;

// Chinese and Japanese have no spaces, so their characters end a word here.
const WORDS =
  /\s+|[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}\u3000-\u303f]+|[^\s\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}\u3000-\u303f]+/gu;

const EDGE = "()[\\]\"'“”‘’«»‹›（）,.;:!?，；：！？…";
const EDGES = new RegExp(`^([${EDGE}]*)(.*?)([${EDGE}]*)$`, "u");

/**
 * One line feed for each kind of line end, and no invisible characters. Two
 * joiners stay, because Persian, Hindi, and emoji need them.
 */
export function cleanText(text: string): string {
  return pipe(
    text,
    S.replaceByRe(/\r\n?|[\u0085\u2028\u2029]/g, "\n"),
    S.replaceByRe(/[\t\v\f]/g, " "),
    S.replaceByRe(/(?![\n\u200c\u200d])[\p{Cc}\p{Cf}\p{Cs}\p{Co}]/gu, ""),
  );
}

function isLive(word: string): boolean {
  const plain = pipe(word, S.replaceByRe(/[\u200c\u200d]/g, ""));
  return LIVE_TEXT.test(plain.normalize("NFKC"));
}

function chunksOfWord(word: string): ReadonlyArray<Chunk> {
  if (!isLive(word)) return [{ text: word, code: false }];
  const [, before = "", core = "", after = ""] = EDGES.exec(word) ?? [];
  return pipe(
    [
      { text: before, code: false },
      { text: core, code: true },
      { text: after, code: false },
    ],
    A.filter((chunk) => S.isNotEmpty(chunk.text)),
  );
}

/** Text in plain and code chunks. It must be clean, and one line. */
export function chunksOf(text: string): ReadonlyArray<Chunk> {
  return pipe(
    [...text.matchAll(WORDS)],
    A.map((match) =>
      S.isEmpty(S.trim(match[0]))
        ? [{ text: " ", code: false }]
        : chunksOfWord(match[0]),
    ),
    A.flat,
  );
}

function codeSpan(text: string): string {
  const runs = A.map([...text.matchAll(/`+/g)], (run) => run[0].length);
  const fence = "`".repeat(Math.max(0, ...runs) + 1);
  const pad = /^`|`$/.test(text) ? " " : "";
  return `${fence}${pad}${text}${pad}${fence}`;
}

function chunkMarkdown(chunk: Chunk): string {
  if (chunk.code) return codeSpan(chunk.text);
  return S.replaceByRe(chunk.text, /[\\`*_[\]<>#|~&]/g, "\\$&");
}

export function segmentText(segment: Segment): string {
  return pipe(
    segment.chunks,
    A.map((chunk) => chunk.text),
    A.join(""),
  );
}

/**
 * Marks are written as tags: `**` stays literal between some letters and
 * punctuation, which is common in Chinese, and a tag never does.
 */
function segmentMarkdown(segment: Segment): string {
  const text = pipe(segment.chunks, A.map(chunkMarkdown), A.join(""));
  if (S.isEmpty(S.trim(text))) return text;
  const bold = segment.bold ? `<strong>${text}</strong>` : text;
  const italic = segment.italic ? `<em>${bold}</em>` : bold;
  return segment.underline ? `<ins>${italic}</ins>` : italic;
}

/** One line of Markdown that cannot start a block of its own. */
export function lineMarkdown(segments: ReadonlyArray<Segment>): string {
  return pipe(
    segments,
    A.map(segmentMarkdown),
    A.join(""),
    S.trim,
    S.replaceByRe(/^[-+=:]/, "\\$&"),
    S.replaceByRe(/^(\d+)([.)])(?=\s|$)/, "$1\\$2"),
  );
}

export function lineText(segments: ReadonlyArray<Segment>): string {
  return pipe(segments, A.map(segmentText), A.join(""), S.trim);
}

export function plainSegment(text: string): Segment {
  return {
    bold: false,
    italic: false,
    underline: false,
    chunks: chunksOf(text),
  };
}

/** A short text on one line, such as a name or a title, with no formatting. */
export function cleanLine(text: string): string {
  return pipe(cleanText(text), S.replaceByRe(/\s+/g, " "), S.trim);
}

/** A name or a table cell as Markdown. */
export function safeInline(text: string): string {
  return lineMarkdown([
    plainSegment(S.replaceByRe(cleanLine(text), /\|/g, "/")),
  ]);
}

/**
 * An issue title. GitHub reads only code spans in one, so nothing is escaped,
 * and a backtick of the reporter becomes an apostrophe.
 */
export function safeTitle(text: string): string {
  return pipe(
    chunksOf(S.replaceByRe(cleanLine(text), /`/g, "'")),
    A.map((chunk) => (chunk.code ? `\`${chunk.text}\`` : chunk.text)),
    A.join(""),
  );
}
