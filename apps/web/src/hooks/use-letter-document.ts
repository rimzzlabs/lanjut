import { getLetter } from "@lanjut/resume/db";
import {
  type ResolvedLetter,
  resolveLetter,
} from "@lanjut/resume/letter/resolve-letter";
import { useMemo } from "react";
import { useResumeStore } from "@/lib/store";
import { useStoredDocument } from "./use-stored-document";

/**
 * One stored letter of the open résumé, for display only. Null until both are
 * read.
 */
export function useLetterDocument(
  id: string,
  updatedAt: string,
): ResolvedLetter | null {
  const letter = useStoredDocument({ id, updatedAt, read: getLetter });
  const resume = useResumeStore((state) => state.open);

  return useMemo(() => {
    if (!letter || resume?.id !== letter.resumeId) return null;
    return resolveLetter(letter, resume);
  }, [letter, resume]);
}
