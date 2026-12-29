import { useEffectEvent, useLayoutEffect } from "react";

/**
 * Holds the paper still while a list is open. A modal list locks the document,
 * but the pages scroll in a box of their own. That box draws its own scrollbar,
 * so nothing moves when the lock goes on or off.
 */
export function usePaperScrollLock(
  isLocked: boolean,
  find: () => HTMLElement | null,
): void {
  const viewport = useEffectEvent(
    () =>
      find()?.closest<HTMLElement>('[data-slot="scroll-area-viewport"]') ??
      null,
  );

  // The scroll of the paper belongs to the browser.
  useLayoutEffect(() => {
    const box = isLocked ? viewport() : null;
    if (!box) return;
    const before = box.style.overflow;
    box.style.overflow = "hidden";
    return () => {
      box.style.overflow = before;
    };
  }, [isLocked]);
}
