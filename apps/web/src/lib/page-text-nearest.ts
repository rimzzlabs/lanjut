import { A, O, pipe } from "@mobily/ts-belt";

export interface PagePoint {
  x: number;
  y: number;
}

/** A printed line of a text, or the part of it that one format covers. */
export interface TextLine<T> {
  text: T;
  left: number;
  right: number;
  top: number;
  bottom: number;
}

interface NearestLine<T> {
  text: T;
  /** The point moved into the line, where a caret can stand. */
  at: PagePoint;
}

/** Keeps the moved point off the edge, where the next element starts. */
const EDGE_PX = 0.5;

function outside(value: number, from: number, to: number): number {
  return Math.max(from - value, value - to, 0);
}

function middle<T>(line: TextLine<T>): number {
  return (line.top + line.bottom) / 2;
}

/** Whether two lines stand side by side, also in letters of another size. */
function isSameRow<T>(one: TextLine<T>, other: TextLine<T>): boolean {
  const shared =
    Math.min(one.bottom, other.bottom) - Math.max(one.top, other.top);
  const lower = Math.min(one.bottom - one.top, other.bottom - other.top);
  return shared > lower / 2;
}

/**
 * The text that a click beside the texts goes to. The row at the height of the
 * click wins, or else the closest row above or below. In that row, the text
 * with the smallest distance to the side wins. None when the page has no text.
 */
export function nearestLine<T>(
  point: PagePoint,
  lines: ReadonlyArray<TextLine<T>>,
): O.Option<NearestLine<T>> {
  const aside = (line: TextLine<T>) => outside(point.x, line.left, line.right);
  // Tight lines overlap a little, so the closer middle decides between two.
  const byHeight = (one: TextLine<T>, other: TextLine<T>) =>
    outside(point.y, one.top, one.bottom) -
      outside(point.y, other.top, other.bottom) ||
    Math.abs(point.y - middle(one)) - Math.abs(point.y - middle(other)) ||
    aside(one) - aside(other);

  return pipe(
    A.head(A.sort(lines, byHeight)),
    O.flatMap((closest) =>
      pipe(
        A.filter(lines, (line) => isSameRow(closest, line)),
        A.sort((one, other) => aside(one) - aside(other)),
        A.head,
      ),
    ),
    O.map((line) => {
      const edge = Math.min(EDGE_PX, (line.right - line.left) / 2);
      const x = Math.min(
        Math.max(point.x, line.left + edge),
        line.right - edge,
      );
      return { text: line.text, at: { x, y: middle(line) } };
    }),
  );
}
