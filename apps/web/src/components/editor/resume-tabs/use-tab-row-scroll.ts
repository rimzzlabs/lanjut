import { type RefObject, useEffect, useRef } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { hiddenSides, scrollToShow } from "@/lib/tab-row-scroll";

function viewportOf(row: HTMLElement): HTMLElement | null {
  return row.closest<HTMLElement>('[data-slot="scroll-area-viewport"]');
}

function readView(row: HTMLElement, viewport: HTMLElement) {
  return {
    view: viewport.clientWidth,
    row: row.offsetWidth,
    scrolled: viewport.scrollLeft,
  };
}

/** Brings the active tab into view, when the row cuts it. */
function showActiveTab(row: HTMLElement, behavior: ScrollBehavior): void {
  // A drag scrolls the row by itself.
  if (row.hasAttribute("data-dragging")) return;
  const viewport = viewportOf(row);
  const tab = row.querySelector("[data-active-tab]");
  if (!viewport || !tab) return;
  const origin = row.getBoundingClientRect().left;
  const box = tab.getBoundingClientRect();
  const view = readView(row, viewport);
  const left = scrollToShow({
    ...view,
    start: box.left - origin,
    end: box.right - origin,
  });
  if (Math.abs(left - view.scrolled) < 1) return;
  viewport.scrollTo({ left, behavior });
}

/** Tells the fades in `.resume-tab-row` how much of the row is hidden. */
function markHiddenSides(row: HTMLElement, viewport: HTMLElement): void {
  const { before, after } = hiddenSides(readView(row, viewport));
  viewport.style.setProperty("--row-before", `${before}px`);
  viewport.style.setProperty("--row-after", `${after}px`);
}

/**
 * Keeps the active tab whole: after a move to another tab, and after each
 * change of a width, of the strip or of a title. A scroll by hand changes no
 * width, so the row stays where the person leaves it.
 */
export function useTabRowScroll(
  activeId: string | undefined,
): RefObject<HTMLUListElement | null> {
  const ref = useRef<HTMLUListElement>(null);
  const reduceMotion = useReducedMotionPreference();

  // The scroll position and the sizes belong to the browser.
  useEffect(() => {
    const row = ref.current;
    const viewport = row && viewportOf(row);
    if (!row || !viewport) return;
    const mark = () => markHiddenSides(row, viewport);
    const observer = new ResizeObserver(() => {
      showActiveTab(row, "instant");
      mark();
    });
    observer.observe(viewport);
    observer.observe(row);
    viewport.addEventListener("scroll", mark, { passive: true });
    return () => {
      observer.disconnect();
      viewport.removeEventListener("scroll", mark);
    };
  }, []);

  useEffect(() => {
    if (!ref.current || activeId === undefined) return;
    showActiveTab(ref.current, reduceMotion ? "instant" : "smooth");
  }, [activeId, reduceMotion]);

  return ref;
}
