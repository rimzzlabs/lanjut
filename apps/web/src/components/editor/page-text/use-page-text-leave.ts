import type { Editor } from "@tiptap/react";
import { useEffect, useEffectEvent } from "react";

// The menu, its link popover, and the two guards that a popover puts around
// itself to catch Tab.
const PART_OF_TEXT = "[data-rich-text-menu], [data-base-ui-focus-guard]";

/**
 * Calls `onLeave` when the person goes on somewhere else. The menu and its
 * link popover are part of the text, although they sit outside it. A blur
 * alone does not close the text: another window or browser tab can cause it,
 * and so does the move of the block to another page.
 */
export function usePageTextLeave(editor: Editor, onLeave: () => void): void {
  const leave = useEffectEvent(onLeave);

  useEffect(() => {
    const text = editor.view.dom;
    let pressedInside = true;

    const isInside = (target: EventTarget | null) => {
      if (!(target instanceof Element)) return false;
      return text.contains(target) || target.closest(PART_OF_TEXT) !== null;
    };
    // Asks where the focus is, not what the event names. When focus opens the
    // text, React mounts it while that same event is on its way up, so this
    // listener hears it too, with the replaced printed text as its target.
    const onFocusIn = () => {
      if (!isInside(document.activeElement)) leave();
    };
    const onPointerDown = (event: PointerEvent) => {
      pressedInside = isInside(event.target);
    };
    // Safari gives a pressed button no focus, so no `focusin` follows there.
    const onBlur = () => {
      setTimeout(() => {
        const idle = document.activeElement === document.body;
        if (idle && document.hasFocus() && !pressedInside) leave();
      });
    };

    document.addEventListener("focusin", onFocusIn);
    document.addEventListener("pointerdown", onPointerDown, true);
    text.addEventListener("blur", onBlur);
    return () => {
      document.removeEventListener("focusin", onFocusIn);
      document.removeEventListener("pointerdown", onPointerDown, true);
      text.removeEventListener("blur", onBlur);
    };
  }, [editor]);
}
