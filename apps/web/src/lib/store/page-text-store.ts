import { create } from "zustand";
import { isEditFrozen } from "../edit-lock";
import {
  type PageTextAddress,
  type PageTextValue,
  readPageLine,
  withPageText,
} from "../page-text";
import type { UndoHistory } from "../undo-history";
import { useResumeStore } from "./resume-store";

export interface PageTextEdit {
  address: PageTextAddress;
  value: PageTextValue;
}

interface PageTextState {
  /** The last edit made on the résumé page, for the forms that show its text. */
  edit: PageTextEdit | null;
}

export const usePageTextStore = create<PageTextState>()(() => ({ edit: null }));

/**
 * Writes an edit made on the résumé page, as one form write would: one undo
 * step for the edits that land close together, and the usual save. Open forms
 * then take the text over, so none of them writes an older one back. False
 * when the résumé did not take it: it is frozen, or the text is gone.
 */
export function writePageText(edit: PageTextEdit): boolean {
  const before = useResumeStore.getState().open;
  if (!before) return false;
  useResumeStore
    .getState()
    .updateOpen((resume) => withPageText(resume, edit.address, edit.value));
  if (useResumeStore.getState().open === before) return false;
  usePageTextStore.setState({ edit });
  return true;
}

/**
 * Puts the text back that the visit started with, as if the person never
 * changed it. False when the résumé did not take it.
 */
export function takeBackPageText(
  edit: PageTextEdit,
  mark: UndoHistory,
): boolean {
  const { open, takeBackOpen } = useResumeStore.getState();
  if (!open || isEditFrozen("resume", open.id)) return false;
  takeBackOpen((resume) => {
    const stored = readPageLine(resume, edit.address);
    if (stored === edit.value) return resume;
    return withPageText(resume, edit.address, edit.value);
  }, mark);
  usePageTextStore.setState({ edit });
  return true;
}
