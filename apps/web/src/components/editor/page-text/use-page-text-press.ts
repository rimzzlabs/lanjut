import { A, O } from "@mobily/ts-belt";
import {
  type MouseEvent,
  type RefObject,
  useEffect,
  useEffectEvent,
  useRef,
} from "react";
import {
  nearestLine,
  type PagePoint,
  type TextLine,
} from "@/lib/page-text-nearest";
import type { PageTextArrival } from "./page-text-context";
import { isDragged, pointedRange } from "./page-text-range";

/** The texts that a person types in. Dates, levels, and contacts are buttons. */
const TYPED_TEXT = '[data-page-text][role="textbox"]';

/** The printed lines of a text. A placeholder is drawn by CSS and has no text. */
function linesOf(text: HTMLElement): ReadonlyArray<TextLine<HTMLElement>> {
  const walker = document.createTreeWalker(text, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  const collect = (found: ReadonlyArray<DOMRect>): ReadonlyArray<DOMRect> => {
    const node = walker.nextNode();
    if (!node) return found;
    range.selectNodeContents(node);
    return collect(A.concat(found, Array.from(range.getClientRects())));
  };
  const printed = collect([]);
  const rects = A.isEmpty(printed)
    ? Array.from(text.getClientRects())
    : printed;
  return A.filterMap(rects, (rect) => {
    if (rect.height === 0) return O.None;
    const { left, right, top, bottom } = rect;
    return O.Some({ text, left, right, top, bottom });
  });
}

/** The page under the pointer, when the pointer is beside its texts and values. */
function emptyPlace(event: MouseEvent): HTMLElement | null {
  const { target } = event;
  if (!(target instanceof Element) || target.closest("[data-page-text]")) {
    return null;
  }
  return target.closest<HTMLElement>('[data-slot="resume-page"]');
}

function hasOpenPopover(): boolean {
  return Boolean(document.activeElement?.closest("[data-rich-text-menu]"));
}

interface PageTextPressParams {
  editable: boolean;
  /** Whether a list or a popover of the page is open. */
  isPicking: boolean;
  opensOnFocus: RefObject<PageTextArrival | null>;
}

/** A click on an empty place of a page puts the caret in the nearest text. */
export function usePageTextPress(params: PageTextPressParams) {
  const { editable, isPicking, opensOnFocus } = params;
  const pressedAt = useRef<PagePoint | null>(null);
  const closesPopover = useRef(false);

  const onPress = useEffectEvent(() => {
    closesPopover.current = isPicking || hasOpenPopover();
  });

  // A press outside closes a popover before the page hears of the press, so
  // the window asks first whether one is open.
  useEffect(() => {
    if (!editable) return;
    const listener = () => onPress();
    window.addEventListener("pointerdown", listener, true);
    return () => window.removeEventListener("pointerdown", listener, true);
  }, [editable]);

  const onMouseDown = (event: MouseEvent) => {
    pressedAt.current = null;
    if (!emptyPlace(event)) return;
    if (event.detail > 1) {
      // The second press of a double click selects a word far from here.
      event.preventDefault();
      return;
    }
    if (event.button !== 0 || event.shiftKey || closesPopover.current) return;
    pressedAt.current = { x: event.clientX, y: event.clientY };
  };

  // The press took the focus, so the text in use is closed and the page shows
  // what it left. The lines are measured now, not before.
  const onClick = (event: MouseEvent) => {
    const start = pressedAt.current;
    pressedAt.current = null;
    const at = { x: event.clientX, y: event.clientY };
    const page = emptyPlace(event);
    if (!start || !page || isDragged(start, at)) return;
    const texts = Array.from(page.querySelectorAll<HTMLElement>(TYPED_TEXT));
    O.tap(nearestLine(at, A.flatMap(texts, linesOf)), (near) => {
      // A line that is scrolled out of view has no place to point at.
      const isBelow = at.y > near.at.y;
      const range =
        pointedRange(near.text, near.at) ?? (isBelow ? "end" : null);
      opensOnFocus.current = { range, byPointer: true };
      near.text.focus({ preventScroll: true });
      opensOnFocus.current = null;
    });
  };

  return editable ? { onMouseDown, onClick } : {};
}
