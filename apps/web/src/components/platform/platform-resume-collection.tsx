import {
  filterResumeIndex,
  type ResumeIndexEntry,
  sortResumeIndex,
} from "@lanjut/resume";
import { A, O, S } from "@mobily/ts-belt";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { useResumeSort } from "@/hooks/use-resume-sort";
import { type LibraryView, useLibraryViewStore } from "@/lib/store";
import { PlatformResumeCollectionHeader } from "./platform-resume-collection-header";
import { PlatformResumeGrid } from "./platform-resume-grid/platform-resume-grid";
import { PlatformResumeGridEmptySearch } from "./platform-resume-grid/platform-resume-grid-empty-search";
import { PlatformResumeList } from "./platform-resume-list/platform-resume-list";

interface PlatformResumeCollectionProps {
  index: readonly ResumeIndexEntry[];
  query: string;
}

/**
 * Every saved résumé, searched and sorted, as a grid or a list, under the one
 * block that acts on it. The résumé edited last carries a label, so it stays
 * easy to find under any sort.
 */
export function PlatformResumeCollection(props: PlatformResumeCollectionProps) {
  const t = useTranslations("platform.library");
  const headingId = useId();
  const [sort] = useResumeSort();
  const view = useLibraryViewStore((state) => state.view);
  // The index is kept newest first.
  const latestId = O.mapWithDefault(
    A.head(props.index),
    undefined,
    (resume) => resume.id,
  );
  const results = sortResumeIndex(
    filterResumeIndex(props.index, props.query),
    sort,
  );

  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-6">
      <PlatformResumeCollectionHeader
        headingId={headingId}
        heading={t("all")}
        count={A.length(results)}
      />
      <PlatformResumeResults
        resumes={results}
        query={props.query}
        view={view}
        latestId={latestId}
      />
    </section>
  );
}

function PlatformResumeResults(props: {
  resumes: readonly ResumeIndexEntry[];
  query: string;
  view: LibraryView;
  latestId: string | undefined;
}) {
  if (A.isEmpty(props.resumes)) {
    return <PlatformResumeGridEmptySearch query={S.trim(props.query)} />;
  }
  if (props.view === "list")
    return (
      <PlatformResumeList resumes={props.resumes} latestId={props.latestId} />
    );
  return (
    <PlatformResumeGrid resumes={props.resumes} latestId={props.latestId} />
  );
}
