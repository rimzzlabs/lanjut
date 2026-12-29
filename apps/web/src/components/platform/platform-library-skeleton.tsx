import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A, F } from "@mobily/ts-belt";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { useProfileResumeCount } from "@/hooks/use-profile-resumes";
import { type LibraryView, useLibraryViewStore } from "@/lib/store";
import { PlatformEmptyState } from "./platform-empty-state";
import { PlatformLibraryContributors } from "./platform-library-contributors";
import { PlatformLibraryEmpty } from "./platform-library-empty";
import { PlatformPaperSkeleton } from "./platform-paper-skeleton";
import { PlatformResumeCollectionHeader } from "./platform-resume-collection-header";
import { RESUME_GRID } from "./platform-resume-grid/platform-resume-grid";
import { PlatformResumePaper } from "./platform-resume-paper";
import { PlatformResumeReadinessLineSkeleton } from "./platform-resume-readiness";
import { useIsStaticShell } from "./platform-static-shell";

const MAX_CARDS = 8;
const UNCOUNTED_CARDS = 4;
const LIBRARY_VIEWS: ReadonlyArray<LibraryView> = ["grid", "list"];

/**
 * The library while it loads. Everything that needs no data is real: the
 * headings and the contributors (which load on their own). Once the résumés
 * are counted, the collection takes the shape it will have, in the chosen
 * view.
 */
export function PlatformLibrarySkeleton() {
  const count = useProfileResumeCount();

  if (count === null) return <PlatformLibraryUncountedSkeleton />;

  if (count === 0) {
    return (
      <>
        <PlatformLibraryEmpty />
        <PlatformLibraryContributors />
      </>
    );
  }

  return (
    <>
      <PlatformResumeCollectionSkeleton count={Math.min(count, MAX_CARDS)} />
      <PlatformLibraryContributors />
    </>
  );
}

/**
 * Before the résumés are counted, as in the static shell. The library opens
 * on the empty state or on the collection, so both are here. globals.css
 * shows the one that the last page load had (the head script marks it on
 * <html>).
 */
function PlatformLibraryUncountedSkeleton() {
  return (
    <>
      <div className="contents" data-library-loading="empty">
        <PlatformEmptyState scope="unknown" />
      </div>
      <div className="contents" data-library-loading="some">
        <PlatformResumeCollectionSkeleton count={UNCOUNTED_CARDS} />
      </div>
      <PlatformLibraryContributors />
    </>
  );
}

/**
 * The static shell cannot read the saved view, so it holds the grid and the
 * list, and globals.css shows the one that the head script found. Inside the
 * app the view is known, so only that one renders.
 */
function PlatformResumeCollectionSkeleton(props: { count: number }) {
  const t = useTranslations("platform.library");
  const headingId = useId();
  const isStatic = useIsStaticShell();
  const view = useLibraryViewStore((state) => state.view);
  const keys = A.makeWithIndex(props.count, F.identity);

  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-6">
      <PlatformResumeCollectionHeader
        headingId={headingId}
        heading={t("all")}
      />
      {!isStatic && (
        <PlatformResumeCollectionSkeletonItems view={view} keys={keys} />
      )}
      {isStatic &&
        LIBRARY_VIEWS.map((item) => (
          <div key={item} className="contents" data-library-items={item}>
            <PlatformResumeCollectionSkeletonItems view={item} keys={keys} />
          </div>
        ))}
    </section>
  );
}

function PlatformResumeCollectionSkeletonItems(props: {
  view: LibraryView;
  keys: ReadonlyArray<number>;
}) {
  if (props.view === "list") {
    return (
      <ul className="-mx-2 flex flex-col gap-1">
        {props.keys.map((key) => (
          <li key={key} className="flex items-center gap-4 p-2 pr-3">
            <PlatformResumePaper className="w-11 shrink-0">
              <PlatformPaperSkeleton />
            </PlatformResumePaper>
            <div className="flex flex-1 flex-col gap-1.5">
              <Skeleton className="h-4 w-1/3" />
              <Skeleton className="h-3 w-1/4" />
            </div>
            <div className="w-32 shrink-0 max-md:hidden">
              <PlatformResumeReadinessLineSkeleton />
            </div>
            <Skeleton className="size-8" />
          </li>
        ))}
      </ul>
    );
  }

  return (
    <div className="@container">
      <div className={RESUME_GRID}>
        {props.keys.map((key) => (
          <div key={key} className="flex flex-col gap-4">
            <PlatformResumePaper>
              <PlatformPaperSkeleton />
            </PlatformResumePaper>
            <div className="flex flex-col gap-1.5">
              <Skeleton className="h-4 w-2/5" />
              <Skeleton className="h-3 w-1/2" />
              <PlatformResumeReadinessLineSkeleton />
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
