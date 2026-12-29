import type { JSONContent } from "@tiptap/core";
import { create } from "zustand";
import { type PageTextAddress, withPageText } from "../page-text";
import { useResumeStore } from "./resume-store";

export interface PageTextEdit {
  address: PageTextAddress;
  value: JSONContent;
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
