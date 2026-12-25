import { A, S } from "@mobily/ts-belt";
import { useHydrateProfiles } from "@/hooks/use-hydrate-profiles";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import {
  useProfileLibraryReady,
  useProfileResumes,
} from "@/hooks/use-profile-resumes";
import { useResumeSearchQuery } from "@/hooks/use-resume-search";
import { useResumeStore } from "@/lib/store";
import { PlatformLibraryContributors } from "./platform-library-contributors";
import { PlatformLibraryEmpty } from "./platform-library-empty";
import { PlatformLibrarySkeleton } from "./platform-library-skeleton";
import { PlatformResumeCollection } from "./platform-resume-collection";
import { PlatformResumeGridError } from "./platform-resume-grid/platform-resume-grid-error";

/**
 * The library body for the active profile: every résumé in one collection,
 * the one edited last on top under the default sort, then the people who
 * build Lanjut. A search shows only the matches.
 */
export function PlatformLibrary() {
  useHydrateResumeLibrary();
  useHydrateProfiles();
  const ready = useProfileLibraryReady();
  const indexStatus = useResumeStore((state) => state.indexStatus);
  const resumes = useProfileResumes();
  const [query] = useResumeSearchQuery();

  if (indexStatus === "error") return <PlatformResumeGridError />;
  if (!ready) return <PlatformLibrarySkeleton />;

  if (A.isEmpty(resumes)) {
    return (
      <>
        <PlatformLibraryEmpty />
        <PlatformLibraryContributors />
      </>
    );
  }

  if (S.isNotEmpty(S.trim(query))) {
    return <PlatformResumeCollection index={resumes} query={query} />;
  }

  return (
    <>
      <PlatformResumeCollection index={resumes} query={query} />
      <PlatformLibraryContributors />
    </>
  );
}
