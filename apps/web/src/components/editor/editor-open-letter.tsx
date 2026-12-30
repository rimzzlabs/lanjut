import { useEffect } from "react";
import { LetterConflictNotice } from "@/components/letter/editor/letter-conflict-notice";
import { useEditorLetter } from "@/hooks/use-editor-letter";
import { showLetter } from "@/lib/shown-letter";

/**
 * Loads the letter that the address names, and asks about its conflicts. It
 * tells the rest of the app which letter is on screen, because a letter has no
 * edit lock of its own.
 */
export function EditorOpenLetter(props: { id: string; resumeId: string }) {
  const { id, resumeId } = props;
  useEditorLetter({ id, resumeId });
  useEffect(() => showLetter(id), [id]);

  return <LetterConflictNotice />;
}
