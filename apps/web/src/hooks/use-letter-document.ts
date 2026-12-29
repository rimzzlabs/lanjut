import { getLetter } from "@lanjut/resume/db";
import { useStoredDocument } from "./use-stored-document";

/** One stored cover letter, for display only. */
export function useLetterDocument(id: string, updatedAt: string) {
  return useStoredDocument({ id, updatedAt, read: getLetter });
}
