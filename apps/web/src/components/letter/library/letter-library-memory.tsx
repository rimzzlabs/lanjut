import { useEffect } from "react";
import { useProfileLetterCount } from "@/hooks/use-profile-letters";
import { rememberLetters } from "@/lib/library-memory";

/**
 * Remembers whether the active profile holds a cover letter, so the next page
 * load opens their list on a loading state of the right shape. Writing to
 * storage is an external-system effect.
 */
export function LetterLibraryMemory() {
  const count = useProfileLetterCount();

  useEffect(() => {
    if (count !== null) rememberLetters(count > 0);
  }, [count]);

  return null;
}
