import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { useEffect, useMemo } from "react";
import { lettersOf } from "@/lib/letter-address";
import { useLetterStore } from "@/lib/store";

/**
 * Loads the list of cover letters once. The store says whether it did, so
 * several consumers share one read. Synchronizing with IndexedDB is a valid
 * effect.
 */
function useHydrateLetters() {
  useEffect(() => {
    const { indexStatus, hydrateIndex } = useLetterStore.getState();
    if (indexStatus === "idle") void hydrateIndex();
  }, []);
}

/** The cover letters of one résumé, newest first. Empty until they load. */
export function useResumeLetters(
  resumeId: string | undefined,
): ReadonlyArray<LetterIndexEntry> {
  useHydrateLetters();
  const index = useLetterStore((state) => state.index);

  return useMemo(
    () => (resumeId === undefined ? [] : lettersOf(index, resumeId)),
    [index, resumeId],
  );
}
