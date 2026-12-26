import { A } from "@mobily/ts-belt";
import { PlatformPageScroll } from "@/components/platform/platform-page-scroll";
import { useApplications } from "@/hooks/use-applications";
import { useHydrateProfiles } from "@/hooks/use-hydrate-profiles";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import {
  NEW_APPLICATION,
  useTrackerSelection,
} from "@/hooks/use-tracker-selection";
import { useTrackerStage } from "@/hooks/use-tracker-stage";
import { TrackerEmpty } from "./tracker-empty";
import { TrackerHeader } from "./tracker-header";
import { TrackerList } from "./tracker-list";
import { TrackerSheet } from "./tracker-sheet";
import { TrackerListSkeleton } from "./tracker-skeleton";
import { TrackerStageFilter } from "./tracker-stage-filter";

/** The job tracker: every application of the active profile. */
export function TrackerPage() {
  useHydrateProfiles();
  useHydrateResumeLibrary();
  const { applications, ready } = useApplications();
  const [stage] = useTrackerStage();
  const [, setSelection] = useTrackerSelection();
  const shown =
    stage === "all"
      ? applications
      : A.filter(applications, (item) => item.stage === stage);

  return (
    <PlatformPageScroll>
      <TrackerHeader onCreate={() => void setSelection(NEW_APPLICATION)} />
      {!ready && <TrackerListSkeleton />}
      {ready && A.isEmpty(applications) && <TrackerEmpty />}
      {ready && !A.isEmpty(applications) && (
        <div className="flex flex-col gap-4">
          <TrackerStageFilter applications={applications} />
          <TrackerList
            applications={shown}
            onOpen={(id) => void setSelection(id)}
          />
        </div>
      )}
      <TrackerSheet applications={applications} />
    </PlatformPageScroll>
  );
}
