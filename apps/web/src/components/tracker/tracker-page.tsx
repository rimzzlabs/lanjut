import { A, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { PlatformPageScroll } from "@/components/platform/platform-page-scroll";
import { useApplications } from "@/hooks/use-applications";
import { useHydrateProfiles } from "@/hooks/use-hydrate-profiles";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import { useTrackerSearch } from "@/hooks/use-tracker-search";
import { useTrackerSelection } from "@/hooks/use-tracker-selection";
import { useTrackerStage } from "@/hooks/use-tracker-stage";
import { NEW_APPLICATION } from "@/lib/tracker-sheet";
import { TrackerEmpty } from "./tracker-empty";
import { filterApplications } from "./tracker-filter";
import { TrackerList } from "./tracker-list";
import { TrackerSheet } from "./tracker-sheet";
import { TrackerListSkeleton } from "./tracker-skeleton";
import { TrackerToolbar } from "./tracker-toolbar";

/** The line under the toolbar when the stage or the search leaves nothing. */
function TrackerNoResults(props: { query: string }) {
  const t = useTranslations("tracker");
  const query = S.trim(props.query);
  const text = S.isEmpty(query)
    ? t("list.noneAtStage")
    : t("toolbar.noMatch", { query });

  return (
    <p className="py-10 text-center text-sm text-muted-foreground">{text}</p>
  );
}

/** The job tracker: every application of the active profile, under one toolbar. */
export function TrackerPage() {
  useHydrateProfiles();
  useHydrateResumeLibrary();
  const t = useTranslations("tracker");
  const { applications, ready } = useApplications();
  const [stage] = useTrackerStage();
  const [query] = useTrackerSearch();
  const [, setSelection] = useTrackerSelection();
  const shown = filterApplications(applications, stage, query);

  return (
    <PlatformPageScroll>
      <h1 className="sr-only">{t("title")}</h1>
      <div className="flex flex-col gap-6">
        <TrackerToolbar
          applications={ready ? applications : undefined}
          onCreate={() => void setSelection(NEW_APPLICATION)}
        />
        {!ready && <TrackerListSkeleton />}
        {ready && A.isEmpty(applications) && <TrackerEmpty />}
        {ready && !A.isEmpty(applications) && (
          <TrackerList
            applications={shown}
            onOpen={(id) => void setSelection(id)}
            empty={<TrackerNoResults query={query} />}
          />
        )}
      </div>
      <TrackerSheet applications={applications} />
    </PlatformPageScroll>
  );
}
