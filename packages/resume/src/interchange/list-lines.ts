import { A, O, S } from "@mobily/ts-belt";
import type { InlineRun, RichBlock, RichList } from "../rich-content";

/** The signs that a list writes before its items. */
export interface ListMarkers {
  bullet: string;
  delimiter: string;
}

/** What the two Markdown writers do in a different way. */
export interface ListStyle {
  /** The text beside the sign of an item. */
  text: (runs: ReadonlyArray<InlineRun>) => string;
  /** A paragraph on a line of its own, which must not read as an item. */
  paragraph: (runs: ReadonlyArray<InlineRun>) => string;
  markers: (blocks: ReadonlyArray<RichBlock>, index: number) => ListMarkers;
}

function startsWithText(list: RichList): boolean {
  const first = O.flatMap(A.head(list.items), A.head);
  return O.mapWithDefault(first, false, (block) => block.type === "paragraph");
}

/** Whether a block of an item must leave a line free above it. */
function needsGap(before: RichBlock, block: RichBlock): boolean {
  if (block.type === "paragraph") return true;
  if (before.type === "list") return before.ordered === block.ordered;
  // Markdown takes these for more words of the paragraph above them.
  return !startsWithText(block) || (block.ordered && block.start !== 1);
}

function indented(line: string, width: number): string {
  return S.isEmpty(line) ? line : `${" ".repeat(width)}${line}`;
}

function contentLines(
  blocks: ReadonlyArray<RichBlock>,
  style: ListStyle,
): ReadonlyArray<string> {
  return Array.from(blocks).flatMap((block, index) => {
    const write = index === 0 ? style.text : style.paragraph;
    const lines =
      block.type === "paragraph"
        ? [write(block.runs)]
        : listLines(block, style, style.markers(blocks, index));
    const before = blocks[index - 1];
    return before && needsGap(before, block) ? ["", ...lines] : lines;
  });
}

/**
 * The Markdown lines of a list. The content of an item starts where its text
 * starts, so a sub-list goes in by the width of the sign above it.
 */
export function listLines(
  list: RichList,
  style: ListStyle,
  markers: ListMarkers,
): ReadonlyArray<string> {
  return Array.from(list.items).flatMap((item, index) => {
    const number = `${list.start + index}${markers.delimiter}`;
    const marker = list.ordered ? number : markers.bullet;
    const lines = contentLines(item, style);
    const inside = (rest: ReadonlyArray<string>) =>
      A.map(rest, (line) => indented(line, S.length(marker) + 1));
    // An item with no text is its sign alone, with the sub-list under it.
    if (item[0]?.type !== "paragraph") return [marker, ...inside(lines)];
    const [first = "", ...rest] = lines;
    return [`${marker} ${first}`, ...inside(rest)];
  });
}
