import { useEffect } from "react";
import { useProfileResumeCount } from "@/hooks/use-profile-resumes";
import { rememberLibrary } from "@/lib/library-memory";

/**
 * Remembers whether the active profile holds a résumé, so the next page load
 * opens the library on a loading state of the right shape. It is in the shell,
 * because the first résumé can also be made, or the last one go, in the editor.
 * Writing to storage is an external-system effect.
 */
export function PlatformLibraryMemory() {
  const count = useProfileResumeCount();

  useEffect(() => {
    if (count !== null) rememberLibrary(count > 0);
  }, [count]);

  return null;
}
