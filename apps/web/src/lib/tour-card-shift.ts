/** The space that stays free between a tour card and the edge of the window. */
export const TOUR_CARD_MARGIN = 8;

/**
 * How far a card moves along one axis to be completely in the window. A card
 * that is larger than the window keeps its start in view.
 */
export function tourCardShift(
  start: number,
  size: number,
  windowSize: number,
): number {
  const last = windowSize - TOUR_CARD_MARGIN - size;
  return Math.max(TOUR_CARD_MARGIN, Math.min(start, last)) - start;
}
