import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A, F } from "@mobily/ts-belt";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { PlatformPageScroll } from "@/components/platform/platform-page-scroll";
import { PlatformPaperSkeleton } from "@/components/platform/platform-paper-skeleton";
import { RESUME_GRID } from "@/components/platform/platform-resume-grid/platform-resume-grid";
import { PlatformResumePaper } from "@/components/platform/platform-resume-paper";
import { PlatformWorkspaceViews } from "@/components/platform/platform-workspace-views";
import { useProfileLetterCount } from "@/hooks/use-profile-letters";
import { LetterCollectionHeader } from "./letter-collection-header";
import { LetterEmptyState } from "./letter-empty-state";

const MAX_CARDS = 8;
const UNCOUNTED_CARDS = 4;

/** The page while its code loads, and the static HTML of its first paint. */
export function LetterLibraryPageSkeleton() {
  const t = useTranslations("letter.library");

  return (
    <PlatformPageScroll>
      <h1 className="sr-only">{t("title")}</h1>
      <PlatformWorkspaceViews />
      <LetterLibrarySkeleton />
    </PlatformPageScroll>
  );
}

/**
 * The letters while they load. Until they are counted, both first states are
 * here, and globals.css shows the one that the head script marked on <html>.
 */
export function LetterLibrarySkeleton() {
  const count = useProfileLetterCount();

  if (count === 0) return <LetterEmptyState />;
  if (count !== null) {
    return <LetterCollectionSkeleton count={Math.min(count, MAX_CARDS)} />;
  }
  return (
    <>
      <div className="contents" data-letters-loading="empty">
        <LetterEmptyState unknown />
      </div>
      <div className="contents" data-letters-loading="some">
        <LetterCollectionSkeleton count={UNCOUNTED_CARDS} />
      </div>
    </>
  );
}

function LetterCollectionSkeleton(props: { count: number }) {
  const headingId = useId();
  const keys = A.makeWithIndex(props.count, F.identity);

  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-6">
      <LetterCollectionHeader headingId={headingId} />
      <div className="@container">
        <div className={RESUME_GRID}>
          {keys.map((key) => (
            <div key={key} className="flex flex-col gap-4">
              <PlatformResumePaper>
                <PlatformPaperSkeleton />
              </PlatformResumePaper>
              <div className="flex flex-col gap-1.5">
                <Skeleton className="h-4 w-2/5" />
                <Skeleton className="h-3 w-1/2" />
              </div>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
