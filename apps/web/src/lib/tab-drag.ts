import { A, O, pipe } from "@mobily/ts-belt";
import {
  CURVE,
  FADE,
  hiddenSides,
  type RowView,
  UNDER_PLUS,
} from "./tab-row-scroll";

interface Span {
  /** The edges on the screen. */
  start: number;
  end: number;
}

interface TabSpan extends Span {
  id: string;
}

interface DragInRow {
  /** How far the pointer moved the tab. */
  x: number;
  tab: Span;
  /** The left edge of the row on the screen. */
  rowStart: number;
  row: RowView;
}

/**
 * How far a dragged tab goes: never out of the row, and clear of the fades and
 * the "+". A tab that the row cuts already can stay where it is, so it does not
 * jump when the drag starts.
 */
export function keepTabInRow(drag: DragInRow): number {
  const { x, tab, rowStart, row } = drag;
  const { before, after } = hiddenSides(row);
  const first = rowStart + CURVE + Math.min(FADE, before);
  const last =
    rowStart +
    row.view -
    CURVE -
    Math.min(FADE, after) -
    Math.min(UNDER_PLUS, after);
  const least = Math.min(0, first - tab.start);
  const most = Math.max(0, last - tab.end);
  return Math.min(most, Math.max(least, x));
}

function middle(span: Span): number {
  return (span.start + span.end) / 2;
}

/**
 * The tab whose place the dragged one takes. Its front edge must pass the middle
 * of a tab, as in a browser, so a wide tab also gets past a narrow one at the
 * end of the row, where it cannot go further.
 */
export function tabUnderDrag(
  tabs: ReadonlyArray<TabSpan>,
  id: string,
  drag: Span,
): O.Option<string> {
  const inOrder = A.sort(tabs, (a, b) => a.start - b.start);
  return pipe(
    A.find(inOrder, (tab) => tab.id === id),
    O.map((own) => {
      const passedLeft = A.find(
        inOrder,
        (tab) => tab.start < own.start && middle(tab) > drag.start,
      );
      const passedRight = pipe(
        inOrder,
        A.filter((tab) => tab.start > own.start && middle(tab) < drag.end),
        A.last,
      );
      if (O.isSome(passedLeft)) return passedLeft.id;
      return O.mapWithDefault(passedRight, id, (tab) => tab.id);
    }),
  );
}
