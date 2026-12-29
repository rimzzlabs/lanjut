import { O } from "@mobily/ts-belt";

/** The place of a caret on the screen, as the editor measures it. */
export interface CaretLine {
  left: number;
  top: number;
  bottom: number;
}

interface CaretBoxParams {
  line: CaretLine;
  /** The size of the letters at the caret, in screen pixels. */
  fontSize: number;
  /** The corner that the drawn caret counts from. */
  origin: { left: number; top: number };
}

export interface CaretBox {
  x: number;
  y: number;
  height: number;
}

export const CARET_WIDTH_PX = 2.5;

/** The caret is a little taller than the letters. */
const HEIGHT_RATIO = 1.2;

/**
 * Where to draw the caret: centered on its place and on its line. None when
 * the browser gave no usable measure, so the native caret shows.
 */
export function caretBox(params: CaretBoxParams): O.Option<CaretBox> {
  const { line, fontSize, origin } = params;
  const height = fontSize * HEIGHT_RATIO;
  const box = {
    x: line.left - origin.left - CARET_WIDTH_PX / 2,
    y: (line.top + line.bottom) / 2 - origin.top - height / 2,
    height,
  };
  const isUsable =
    Number.isFinite(box.x) && Number.isFinite(box.y) && height > 0;
  return isUsable ? O.Some(box) : O.None;
}

type CaretKey = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey">;

/**
 * The side of its place that the caret shows on. Where a line wraps, one place
 * is both the end of a line and the start of the next. A key that goes to the
 * end of a line stays on it, and every other key goes to the next one.
 */
export function caretSide(event: CaretKey): -1 | 1 {
  if (event.key === "End") return -1;
  if (event.metaKey && event.key === "ArrowRight") return -1;
  return event.ctrlKey && event.key === "e" ? -1 : 1;
}
