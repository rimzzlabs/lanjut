import { A, pipe, S } from "@mobily/ts-belt";
import { cutWhere } from "./cut-where";
import type { InlineRun, RichBlock, RichList } from "./rich-content";

/**
 * One printed line of a list, in reading order. Each export draws a list from
 * its rows, so the levels and the numbers are the same everywhere.
 */
export interface RichRow {
  /** 1 for an item of the outer list. */
  level: number;
  /** "none" is a paragraph after the first one of its item. */
  marker: "dot" | "number" | "none";
  /** The number of the item. A dot has none. */
  number?: number;
  runs: ReadonlyArray<InlineRun>;
  /** The list that the item is in. */
  list: RichList;
}

/**
 * A sub-list goes one level in, but only under a text. When its item has no
 * text above it, it takes the level of that item, so no dot stands alone.
 */
function* rowsOf(list: RichList, level: number): Generator<RichRow> {
  let number = list.start;
  for (const item of list.items) {
    let hasMarker = false;
    for (const block of item) {
      if (block.type === "list") {
        yield* rowsOf(block, hasMarker ? level + 1 : level);
        continue;
      }
      const marker = list.ordered ? "number" : "dot";
      yield {
        level,
        marker: hasMarker ? "none" : marker,
        ...(list.ordered && { number }),
        runs: block.runs,
        list,
      };
      hasMarker = true;
    }
    if (hasMarker) number += 1;
  }
}

export function richRows(list: RichList): ReadonlyArray<RichRow> {
  return Array.from(rowsOf(list, 1));
}

function goesOn(list: RichList, before: RichList): boolean {
  if (list.ordered !== before.ordered) return false;
  return !list.ordered || before.start + before.items.length === list.start;
}

function printedBlocks(block: RichBlock): ReadonlyArray<RichBlock> {
  return block.type === "list" ? printedLists(block) : [block];
}

/**
 * The lists that a list prints as. Each item of them starts with a text, so a
 * sub-list with no text above it stands between the items of the outer list.
 */
export function printedLists(list: RichList): ReadonlyArray<RichList> {
  let start = list.start;
  const pieces = list.items.flatMap((item): ReadonlyArray<RichList> => {
    const at = item.findIndex((block) => block.type === "paragraph");
    const lead = at === -1 ? item : item.slice(0, at);
    const lists = lead.flatMap((block) =>
      block.type === "list" ? printedLists(block) : [],
    );
    if (at === -1) return lists;
    const own = {
      ...list,
      start,
      items: [item.slice(at).flatMap(printedBlocks)],
    };
    start += 1;
    return [...lists, own];
  });
  const groups = cutWhere(pieces, (piece, before) => !goesOn(piece, before));
  return groups.map((group) => ({
    ...group[0],
    items: group.flatMap((piece) => piece.items),
  }));
}

function runsText(runs: ReadonlyArray<InlineRun>): string {
  return pipe(
    runs,
    A.map((run) => run.text),
    A.join(""),
    S.trim,
  );
}

function linesOf(block: RichBlock): ReadonlyArray<ReadonlyArray<InlineRun>> {
  if (block.type === "paragraph") return [block.runs];
  return A.map(richRows(block), (row) => row.runs);
}

/** Each paragraph and each item, also one in a sub-list, as plain text. */
export function richTextLines(
  blocks: ReadonlyArray<RichBlock>,
): ReadonlyArray<string> {
  return pipe(blocks, A.flatMap(linesOf), A.map(runsText));
}

const LEVEL_INDENT = "  ";

function rowText(row: RichRow): string {
  const text = runsText(row.runs);
  if (S.isEmpty(text)) return "";
  const sign = row.number === undefined ? "- " : `${row.number}. `;
  const lead = row.marker === "none" ? " ".repeat(S.length(sign)) : sign;
  return `${LEVEL_INDENT.repeat(row.level - 1)}${lead}${text}`;
}

/**
 * The plain-text lines of the .txt export: one for each paragraph and each
 * item. Marks are dropped, because plain text carries no formatting.
 */
export function richBlocksToText(
  blocks: ReadonlyArray<RichBlock>,
): ReadonlyArray<string> {
  return pipe(
    blocks,
    A.flatMap((block) =>
      block.type === "paragraph"
        ? [runsText(block.runs)]
        : A.map(richRows(block), rowText),
    ),
    A.filter(S.isNotEmpty),
  );
}
