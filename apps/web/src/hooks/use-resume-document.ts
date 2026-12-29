import { getResume } from "@lanjut/resume/db";
import { useStoredDocument } from "./use-stored-document";

/** One stored résumé, for display only. */
export function useResumeDocument(id: string, updatedAt: string) {
  return useStoredDocument({ id, updatedAt, read: getResume });
}
