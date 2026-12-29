import { useEffect } from "react";
import { useResumeStore } from "@/lib/store";
import { undoKey } from "@/lib/undo-keys";

/**
 * Text inputs and the rich-text editors keep their own native or TipTap
 * history, and a text on the résumé page takes the keys itself. The
 * document-level shortcut only fires when none of them has focus.
 */
function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.closest("input, textarea, [contenteditable=true]") !== null;
}

export function EditorUndoShortcuts() {
  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      const step = undoKey(event);
      if (!step || isEditableTarget(event.target)) return;
      event.preventDefault();
      useResumeStore.getState()[step]();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  return null;
}
