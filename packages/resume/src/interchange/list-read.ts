import { A, S } from "@mobily/ts-belt";
import { cutWhere } from "../cut-where";
import {
  DEEPEST_LEVEL,
  type InlineRun,
  listStart,
  type RichBlock,
} from "../rich-content";

/** Reads the text of one line. */
type ReadInline = (text: string) => ReadonlyArray<InlineRun>;

/** A line of a rich text, with the item that it belongs to. */
interface Line {
  /** How many items the line is in. An item is in itself. */
  depth: number;
  isItem: boolean;
  ordered: boolean;
  number: number;
  /** The line is under an empty one, so an item starts a new list. */
  isFresh: boolean;
  runs: ReadonlyArray<InlineRun>;
}

/** The items around a line, from the inside out. */
type OpenItem = { column: number; depth: number; outer: OpenItem } | null;

const MARKER = /^(?:[-*]|(\d+)[.)])(?:\s+|$)/;
const TAB_STOP = 4;

/** Fewer spaces than this do not put a line inside the item above it. */
const INSIDE = 2;

/** The column that a line starts in. */
function columnOf(line: string): number {
  const [lead = ""] = /^\s*/.exec(line) ?? [];
  if (!lead.includes("\t")) return lead.length;
  return Array.from(lead).reduce(
    (column, char) =>
      char === "\t" ? column + TAB_STOP - (column % TAB_STOP) : column + 1,
    0,
  );
}

/** The innermost item that a line at this column is in. */
function itemAround(open: OpenItem, column: number): OpenItem {
  let item = open;
  while (item && column < item.column + INSIDE) item = item.outer;
  return item;
}

/** A sign alone is an item only when an item inside it comes next. */
function holdsNext(line: string, next: string | undefined): boolean {
  if (next === undefined || !MARKER.test(S.trim(next))) return false;
  return columnOf(next) >= columnOf(line) + INSIDE;
}

function* readLines(text: string, read: ReadInline): Generator<Line> {
  const lines = text.split(/\r?\n/);
  let open: OpenItem = null;
  let isFresh = false;
  for (const [index, raw] of lines.entries()) {
    const line = S.trim(raw);
    if (S.isEmpty(line)) {
      isFresh = true;
      continue;
    }
    const column = columnOf(raw);
    const around = itemAround(open, column);
    const depth = around?.depth ?? 0;
    const [sign, digits] = MARKER.exec(line) ?? [];
    const rest = S.sliceToEnd(line, sign?.length ?? 0);
    const isItem =
      sign !== undefined &&
      (S.isNotEmpty(rest) || holdsNext(raw, lines[index + 1]));
    open = isItem ? { column, depth: depth + 1, outer: around } : around;
    yield {
      depth: Math.min(isItem ? depth + 1 : depth, DEEPEST_LEVEL),
      isItem,
      ordered: digits !== undefined,
      number: listStart(digits),
      isFresh,
      runs: read(isItem ? rest : line),
    };
    isFresh = false;
  }
}

function startsList(line: Line, before: Line): boolean {
  if (!line.isItem || !before.isItem) return true;
  return line.isFresh || line.ordered !== before.ordered;
}

function paragraphOf(line: Line): ReadonlyArray<RichBlock> {
  if (A.isEmpty(line.runs)) return [];
  return [{ type: "paragraph", runs: line.runs }];
}

function listOf(
  entries: ReadonlyArray<ReadonlyArray<Line>>,
  depth: number,
): ReadonlyArray<RichBlock> {
  const [[first]] = entries;
  if (!first.isItem) return paragraphOf(first);
  const items = A.map(entries, ([own, ...inside]) =>
    A.concat(paragraphOf(own), blocksIn(inside, depth + 1)),
  );
  const present = A.filter(items, A.isNotEmpty);
  if (A.isEmpty(present)) return [];
  const { ordered, number } = first;
  return [
    { type: "list", ordered, start: ordered ? number : 1, items: present },
  ];
}

/** The blocks of an item at `depth`, or of the text itself at 0. */
function blocksIn(
  lines: ReadonlyArray<Line>,
  depth: number,
): ReadonlyArray<RichBlock> {
  const entries = cutWhere(
    lines,
    (line) => line.depth <= depth || (line.isItem && line.depth === depth + 1),
  );
  return A.flatMap(
    cutWhere(entries, ([line], [before]) => startsList(line, before)),
    (group) => listOf(group, depth),
  );
}

/**
 * Reads the paragraphs and the lists of a rich text. Each line is a paragraph
 * or an item. Two spaces or more, or a tab, put a line inside the item above
 * it, so the lists of other programs read too.
 */
export function readBlocks(
  text: string,
  read: ReadInline,
): ReadonlyArray<RichBlock> {
  return blocksIn(Array.from(readLines(text, read)), 0);
}
