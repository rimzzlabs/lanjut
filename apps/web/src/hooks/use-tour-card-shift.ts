import { useAnimationFrame, useMotionValue, useTransform } from "motion/react";
import type { RefObject } from "react";
import { tourCardShift } from "@/lib/tour-card-shift";

// A small shift leaves the arrow on its target. A larger one can put the card
// over the target, and the arrow then points at nothing.
const ARROW_SHIFT = 24;

/**
 * Keeps a tour card in the window. nextstepjs picks a side from a fixed guess
 * of the card's size, so a card can land outside. The position is read on each
 * frame, because the library animates the element around the card.
 */
export function useTourCardShift(ref: RefObject<HTMLElement | null>) {
  const x = useMotionValue(0);
  const y = useMotionValue(0);
  const arrowOpacity = useTransform(() =>
    Math.max(Math.abs(x.get()), Math.abs(y.get())) > ARROW_SHIFT ? 0 : 1,
  );

  useAnimationFrame(() => {
    const card = ref.current;
    if (!card) return;
    const rect = card.getBoundingClientRect();
    const { clientWidth, clientHeight } = document.documentElement;
    x.set(tourCardShift(rect.left - x.get(), rect.width, clientWidth));
    y.set(tourCardShift(rect.top - y.get(), rect.height, clientHeight));
  });

  return { x, y, arrowOpacity };
}
