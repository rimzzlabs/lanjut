import type { OpenDocument } from "./open-document";
import { takeBackPageText, writePageText } from "./page-text-store";
import { markUndoHistory, useResumeStore } from "./resume-store";

/** The open résumé, as the shared parts of the editor see it. */
export const RESUME_DOCUMENT: OpenDocument = {
  kind: "resume",
  store: useResumeStore,
  update: (change) => useResumeStore.getState().updateOpen(change),
  writeText: writePageText,
  startVisit() {
    const mark = markUndoHistory();
    return (edit) => takeBackPageText(edit, mark);
  },
};
