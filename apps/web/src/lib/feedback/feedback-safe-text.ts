import { A, pipe, S } from "@mobily/ts-belt";
import {
  chunksOf,
  cleanText,
  lineMarkdown,
  lineText,
  plainSegment,
  type Segment,
  segmentText,
} from "./feedback-safe-inline";

/**
 * An answer goes from the reporter to a public issue that carries the
 * maintainer's name. So it is never passed on as Markdown: it is read with the
 * few marks that the form writes (`richToMarkdown`), and written again from
 * the lines below. Everything else in it is text.
 */
export interface SafeLine {
  /** "-" or "1." for a list item. */
  marker?: string;
  /** How many list items the line sits in. */
  depth: number;
  segments: ReadonlyArray<Segment>;
}

interface Marks {
  bold: boolean;
  italic: boolean;
  underline: boolean;
}

interface Run extends Marks {
  text: string;
  /** The text is the address of a link. */
  address?: boolean;
}

const NO_MARKS: Marks = { bold: false, italic: false, underline: false };
const MAX_DEPTH = 5;

/** The form indents a nested block by three spaces. */
const INDENT = 3;
const ITEM = /^( *)(-|\d{1,9}\.) +(\S.*)$/;

// In order: an escaped character, a link, a mark, and any other text.
const TOKENS =
  /\\([!-/:-@[-`{-~])|\[((?:\\.|[^\\[\]])*)\]\(<([^<>]*)>\)|(\*\*|_|<\/?ins>)|[^\\*_<[]+|./gsu;

function toggled(marks: Marks, mark: string): Marks {
  if (mark === "**") return { ...marks, bold: !marks.bold };
  if (mark === "_") return { ...marks, italic: !marks.italic };
  return { ...marks, underline: mark === "<ins>" };
}

/** A label cannot hide an address: the address follows it, as text. */
function* linkRuns(label: string, address: string, marks: Marks) {
  const runs = [...runsOf(label, marks)];
  const shown = pipe(
    runs,
    A.map((run) => run.text),
    A.join(""),
    S.trim,
  );
  if (shown === address || S.isEmpty(shown)) {
    yield { ...marks, text: address, address: true };
    return;
  }
  yield* runs;
  yield { ...NO_MARKS, text: " (" };
  yield { ...NO_MARKS, text: address, address: true };
  yield { ...NO_MARKS, text: ")" };
}

// A generator, because a list copied for each of 4000 marks is slow.
function* runsOf(line: string, start: Marks): Generator<Run> {
  let marks = start;
  for (const token of line.matchAll(TOKENS)) {
    const [whole, escaped, label, address, mark] = token;
    if (mark !== undefined) {
      marks = toggled(marks, mark);
    } else if (label !== undefined && address !== undefined) {
      yield* linkRuns(label, S.trim(address), marks);
    } else {
      yield { ...marks, text: escaped ?? whole };
    }
  }
}

function sameLook(a: Run, b: Run): boolean {
  return (
    a.bold === b.bold &&
    a.italic === b.italic &&
    a.underline === b.underline &&
    !a.address &&
    !b.address
  );
}

/**
 * Neighbours with one look become one run. Without this, "\@name" would be
 * two runs, and neither would look like a mention.
 */
function* joined(runs: Iterable<Run>): Generator<Run> {
  let group: Run | undefined;
  for (const run of runs) {
    if (group && sameLook(group, run)) {
      group = { ...group, text: group.text + run.text };
    } else {
      if (group) yield group;
      group = run;
    }
  }
  if (group) yield group;
}

function segmentOf(run: Run): Segment {
  const { bold, italic, underline } = run;
  const chunks =
    run.address && S.isNotEmpty(run.text)
      ? [{ text: run.text, code: true }]
      : chunksOf(run.text);
  return { bold, italic, underline, chunks };
}

function segmentsOf(line: string): ReadonlyArray<Segment> {
  return pipe(
    [...joined(runsOf(line, NO_MARKS))],
    A.map(segmentOf),
    A.filter((segment) => S.isNotEmpty(segmentText(segment))),
  );
}

function depthOf(spaces: string): number {
  return Math.min(MAX_DEPTH, Math.floor(S.length(spaces) / INDENT));
}

function lineOf(line: string): SafeLine {
  const [, spaces = "", marker, text = ""] = ITEM.exec(line) ?? [];
  if (marker === undefined) {
    const [indent = ""] = /^ */.exec(line) ?? [];
    return { depth: depthOf(indent), segments: segmentsOf(S.trim(line)) };
  }
  return { marker, depth: depthOf(spaces), segments: segmentsOf(text) };
}

/** An item with no text goes: under a paragraph it would make a heading. */
function hasPlace(line: SafeLine): boolean {
  return line.marker === undefined || S.isNotEmpty(lineText(line.segments));
}

function linesOf(
  text: string,
  read: (line: string) => SafeLine,
): ReadonlyArray<SafeLine> {
  return pipe(
    S.split(S.trim(cleanText(text)), "\n"),
    A.map(read),
    A.filter(hasPlace),
  );
}

/** An answer of the rich-text editor, sent as the form's own Markdown. */
export function readAnswer(markdown: string): ReadonlyArray<SafeLine> {
  return linesOf(markdown, lineOf);
}

/** An answer of a plain text field: nothing in it is formatting. */
export function readPlainText(text: string): ReadonlyArray<SafeLine> {
  return linesOf(text, (line) => ({
    depth: 0,
    segments: S.isEmpty(S.trim(line)) ? [] : [plainSegment(S.trim(line))],
  }));
}

function widthOf(widths: ReadonlyArray<number>): number {
  return A.reduce(widths, 0, (sum, width) => sum + width);
}

function* markdownLines(lines: ReadonlyArray<SafeLine>): Generator<string> {
  // The width of each open list marker, from the outside in.
  let open: ReadonlyArray<number> = [];
  let previous: { level: number; paragraph: boolean } | undefined;
  let blank = false;
  for (const line of lines) {
    const text = lineMarkdown(line.segments);
    if (S.isEmpty(text)) {
      blank = previous !== undefined;
      continue;
    }
    const depth = Math.min(line.depth, open.length);
    const indent = " ".repeat(widthOf(A.take(open, depth)));
    const paragraph = line.marker === undefined;
    // Without a blank line, Markdown would join the two in one paragraph.
    const apart = paragraph
      ? previous !== undefined && previous.level !== depth
      : previous?.paragraph === true && previous.level === depth;
    if (blank || apart) yield "";
    yield `${indent}${paragraph ? "" : `${line.marker} `}${text}`;
    open = paragraph
      ? A.take(open, depth)
      : [...A.take(open, depth), (line.marker ?? "").length + 1];
    previous = { level: open.length, paragraph };
    blank = false;
  }
}

/** The lines as GitHub Markdown. */
export function linesToMarkdown(lines: ReadonlyArray<SafeLine>): string {
  return [...markdownLines(lines)].join("\n");
}

/** The lines as plain text, for the email. */
export function linesToText(lines: ReadonlyArray<SafeLine>): string {
  return pipe(
    lines,
    A.map((line) => {
      const marker = line.marker === undefined ? "" : `${line.marker} `;
      return S.trimEnd(
        `${"  ".repeat(line.depth)}${marker}${lineText(line.segments)}`,
      );
    }),
    A.join("\n"),
    S.trim,
  );
}
