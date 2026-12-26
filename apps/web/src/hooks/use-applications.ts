import type { Application } from "@lanjut/resume";
import { useEffect } from "react";
import {
  selectActiveProfile,
  useApplicationStore,
  useProfileStore,
} from "@/lib/store";

/**
 * The applications of the active profile, read from IndexedDB when the
 * profile changes. `PlatformWindowSync` reads them again when another window
 * writes one. Synchronizing with IndexedDB is a valid effect.
 */
export function useApplications(): {
  applications: ReadonlyArray<Application>;
  ready: boolean;
} {
  const profilesReady = useProfileStore((state) => state.status === "ready");
  const profileId = useProfileStore((state) => selectActiveProfile(state).id);
  const load = useApplicationStore((state) => state.load);
  const applications = useApplicationStore((state) => state.applications);
  const loaded = useApplicationStore(
    (state) => state.status === "ready" && state.profileId === profileId,
  );

  useEffect(() => {
    if (!profilesReady) return;
    void load(profileId);
  }, [profilesReady, profileId, load]);

  return { applications, ready: profilesReady && loaded };
}
