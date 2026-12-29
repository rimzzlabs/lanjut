import { A, S } from "@mobily/ts-belt";
import type { TextPoint, TextRange } from "@/lib/page-text-document";

/** The printed lines of a text, in the order that `textLines` reads the document. */
function printedLines(box: Element): ReadonlyArray<Element> {
  return A.filter(Array.from(box.querySelectorAll("p, li")), (line) =>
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

/**
 * What the person selected in a printed text, as places in its document.
 * `"across"` when the selection goes on outside this text: it is there to be
 * copied, so the text must not open. Null when nothing in it is selected.
 */
export function selectedRange(box: Element): TextRange | "across" | null {
  const selection = window.getSelection();
  if (!selection || selection.rangeCount === 0) return null;
  const { anchorNode, focusNode, isCollapsed } = selection;
  const inside = box.contains(anchorNode) && box.contains(focusNode);
  if (!inside) return isCollapsed ? null : "across";
  const anchor = pointIn(box, anchorNode, selection.anchorOffset);
  const head = pointIn(box, focusNode, selection.focusOffset);
  if (!anchor || !head) return null;
  return { anchor, head };
}
