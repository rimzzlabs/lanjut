/** The room of a tab's concave curve, which reaches past the tab. */
export const CURVE = 10;
/** The width of the fade over a tab that the row cuts. */
export const FADE = 16;
/** The end of the row that lies under the "+", so nothing shows there. */
export const UNDER_PLUS = 10;

const ROOM_BEFORE = FADE + CURVE;
const ROOM_AFTER = UNDER_PLUS + FADE + CURVE;

export interface RowView {
  /** The width of the part of the row that shows. */
  view: number;
  /** The width of the whole row. */
  row: number;
  /** How far the row is scrolled. */
  scrolled: number;
}

interface TabInRow extends RowView {
  /** The edges of the tab, from the start of the row. */
  start: number;
  end: number;
}

function clamp(value: number, low: number, high: number): number {
  return Math.min(high, Math.max(low, value));
}

/**
 * The scroll position that shows a tab whole, clear of the fades: the nearest
 * one, so a tab that already shows does not move the row.
 */
export function scrollToShow(tab: TabInRow): number {
  const least = tab.end + ROOM_AFTER - tab.view;
  const most = tab.start - ROOM_BEFORE;
  const wanted =
    least > most ? (least + most) / 2 : clamp(tab.scrolled, least, most);
  return clamp(wanted, 0, Math.max(0, tab.row - tab.view));
}

/** How much of the row is hidden at each side. Less than 1px is rounding. */
export function hiddenSides(view: RowView): { before: number; after: number } {
  const before = Math.max(0, view.scrolled);
  const after = Math.max(0, view.row - view.view - view.scrolled);
  return { before: before < 1 ? 0 : before, after: after < 1 ? 0 : after };
}
