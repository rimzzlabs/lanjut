import { useEffect } from "react";
import { useOpenDocument } from "@/hooks/use-open-document";
import { undoKey } from "@/lib/undo-keys";

/**
 * Text inputs and the rich-text editors keep their own native or TipTap
 * history, and a text on the page takes the keys itself. The
 * document-level shortcut only fires when none of them has focus.
 */
function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.closest("input, textarea, [contenteditable=true]") !== null;
}

export function EditorUndoShortcuts() {
  const { store } = useOpenDocument();

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      const step = undoKey(event);
      if (!step || isEditableTarget(event.target)) return;
      event.preventDefault();
      store.getState()[step]();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [store]);

  return null;
}
