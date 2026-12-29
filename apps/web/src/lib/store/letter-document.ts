import { isEditFrozen } from "../edit-lock";
import { withPageText } from "../page-text";
import { markLetterHistory, useLetterStore } from "./letter-store";
import type { OpenDocument } from "./open-document";
import type { PageTextEdit } from "./page-text-store";

function isWritable(): boolean {
  const { open } = useLetterStore.getState();
  return open !== null && !isEditFrozen("letter", open.id);
}

/**
 * Writes one text of the open letter. The side panel reads the store, so it
 * needs no word of the edit, as the forms of a résumé do.
 */
function writeLetterText(edit: PageTextEdit): boolean {
  if (!isWritable()) return false;
  useLetterStore
    .getState()
    .updateOpen((letter) => withPageText(letter, edit.address, edit.value));
  return true;
}

/** The open cover letter, as the shared parts of the editor see it. */
export const LETTER_DOCUMENT: OpenDocument = {
  kind: "letter",
  store: useLetterStore,
  update: (change) => useLetterStore.getState().updateOpen(change),
  writeText: writeLetterText,
  startVisit() {
    const mark = markLetterHistory();
    return (edit) => {
      if (!isWritable()) return false;
      useLetterStore
        .getState()
        .takeBackOpen(
          (letter) => withPageText(letter, edit.address, edit.value),
          mark,
        );
      return true;
    };
  },
};
