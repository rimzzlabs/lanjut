import { A, S } from "@mobily/ts-belt";
import type { TextPoint, TextRange } from "@/lib/page-text-document";
import type { PagePoint } from "@/lib/page-text-nearest";

/** The printed lines of a text, in the order that `textLines` reads the document. */
function printedLines(box: Element): ReadonlyArray<Element> {
  // A plain text is one line itself, inside a heading or a paragraph.
  if (box instanceof HTMLSpanElement) return [box];
  return A.filter(
    Array.from(box.querySelectorAll("p, li")),
    (line) =>
      line.querySelector("p, li") === null &&
      S.isNotEmpty(S.trim(line.textContent ?? "")),
  );
}

function pointIn(
  box: Element,
  node: Node | null,
  offset: number,
): TextPoint | null {
  const index = printedLines(box).findIndex((line) => line.contains(node));
  const line = printedLines(box)[index];
  if (!node || !line) return null;
  const before = document.createRange();
  before.selectNodeContents(line);
  before.setEnd(node, offset);
  return { line: index, offset: before.toString().length };
}

/** A hand moves a little during a click. More than this is a drag. */
const CLICK_SLOP_PX = 4;

export function isDragged(from: PagePoint, to: PagePoint): boolean {
  return Math.hypot(to.x - from.x, to.y - from.y) > CLICK_SLOP_PX;
}

/** The place in a printed text under the pointer. Older Safari has its own call. */
export function pointedRange(box: Element, at: PagePoint): TextRange | null {
  const place = document.caretPositionFromPoint?.(at.x, at.y);
  const old = place ? null : document.caretRangeFromPoint?.(at.x, at.y);
  const point = place
    ? pointIn(box, place.offsetNode, place.offset)
    : pointIn(box, old?.startContainer ?? null, old?.startOffset ?? 0);
  return point && { anchor: point, head: point };
}

/**
 * What the person selected in a printed text, as places in its document.
 * `"across"` when the selection goes on outside this text: it is there to be
 * copied, so the text must not open. Null when nothing in it is selected.
 */
export function selectedRange(box: Element): TextRange | "across" | null {
  const selection = window.getSelection();
  if (!selection || selection.rangeCount === 0) return null;
  const { anchorNode, focusNode } = selection;
  const inside = box.contains(anchorNode) && box.contains(focusNode);
  if (!inside) {
    // An older selection in another part of the page has no say here.
    const across = !selection.isCollapsed && selection.containsNode(box, true);
    return across ? "across" : null;
  }
  const anchor = pointIn(box, anchorNode, selection.anchorOffset);
  const head = pointIn(box, focusNode, selection.focusOffset);
  if (!anchor || !head) return null;
  return { anchor, head };
}
