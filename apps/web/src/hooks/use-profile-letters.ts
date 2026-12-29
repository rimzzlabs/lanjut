import { resolveResumeProfileId } from "@lanjut/resume";
import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { A } from "@mobily/ts-belt";
import { useEffect, useMemo } from "react";
import {
  selectActiveProfile,
  useLetterStore,
  useProfileStore,
} from "@/lib/store";

/**
 * Loads the list of cover letters once. The store says whether it did, so
 * several consumers share one read. Synchronizing with IndexedDB is a valid
 * effect.
 */
export function useHydrateLetters() {
  useEffect(() => {
    const { indexStatus, hydrateIndex } = useLetterStore.getState();
    if (indexStatus === "idle") void hydrateIndex();
  }, []);
}

/** The cover letters of the active profile, newest first. */
export function useProfileLetters(): ReadonlyArray<LetterIndexEntry> {
  const index = useLetterStore((state) => state.index);
  const profiles = useProfileStore((state) => state.profiles);
  const activeId = useProfileStore((state) => selectActiveProfile(state).id);

  return useMemo(
    () =>
      A.filter(
        index,
        (entry) =>
          resolveResumeProfileId(entry.profileId, profiles) === activeId,
      ),
    [index, profiles, activeId],
  );
}

/** How many the active profile holds, or null until both stores load. */
export function useProfileLetterCount(): number | null {
  const indexReady = useLetterStore((state) => state.indexStatus === "ready");
  const profileStatus = useProfileStore((state) => state.status);
  const letters = useProfileLetters();
  const profilesReady = profileStatus === "ready" || profileStatus === "error";
  if (!indexReady || !profilesReady) return null;
  return A.length(letters);
}
