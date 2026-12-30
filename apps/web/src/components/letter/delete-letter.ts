import {
  showDeleteUndo,
  type UndoMessages,
} from "@/components/platform/platform-resume-delete-undo";
import { useLetterStore } from "@/lib/store";

/**
 * Deletes a letter from the disk at once, as for a résumé. The undo puts the
 * same document back.
 */
export async function deleteLetterWithUndo(
  id: string,
  messages: UndoMessages,
): Promise<void> {
  const store = useLetterStore.getState();
  const removed = await store.removeLetter(id);
  if (!removed) return;
  showDeleteUndo(messages, () => store.restoreLetters([removed]));
}
