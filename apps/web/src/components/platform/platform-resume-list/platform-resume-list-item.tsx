import type { ResumeIndexEntry } from "@lanjut/resume";
import { useResumeDocument } from "@/hooks/use-resume-document";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { Link } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { TruncatedLabel } from "../../shared/truncated-label";
import { PlatformResumeGridItemMenu } from "../platform-resume-grid/platform-resume-grid-item-menu";
import { PlatformResumeLatestLabel } from "../platform-resume-latest-label";
import { PlatformResumeMeta } from "../platform-resume-meta";
import { PlatformResumePaper } from "../platform-resume-paper";
import { PlatformResumeReadinessLine } from "../platform-resume-readiness";
import { PlatformResumeSheet } from "../platform-resume-sheet";

interface PlatformResumeListItemProps {
  resume: ResumeIndexEntry;
  /** The résumé edited last. */
  latest: boolean;
}

/**
 * One résumé as a row with no rule around it: the page, the title and its
 * facts, the readiness from `md`, and the menu. The title link stretches over
 * the row, and the menu sits above it.
 */
export function PlatformResumeListItem(props: PlatformResumeListItemProps) {
  const { resume } = props;
  const document = useResumeDocument(resume.id, resume.updatedAt);
  const { length: letters } = useResumeLetters(resume.id);

  return (
    <div className="relative flex items-center gap-4 rounded-xl p-2 pr-3 transition-colors duration-(--motion-2) hover:bg-muted/60 has-focus-visible:bg-muted/60 has-focus-visible:outline-2 has-focus-visible:outline-ring">
      <PlatformResumePaper className="w-11 shrink-0">
        <PlatformResumeSheet document={document} />
      </PlatformResumePaper>

      <div className="@container/facts flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex min-w-0 flex-col items-start gap-x-2 gap-y-0.5 @min-[14rem]/facts:flex-row @min-[14rem]/facts:items-center">
          <h3 className="max-w-full min-w-0 text-sm font-medium">
            <Link
              href={editorHref(resume.id)}
              className="block min-w-0 outline-none after:absolute after:inset-0 after:rounded-xl"
            >
              <TruncatedLabel text={resume.title} />
            </Link>
          </h3>
          {props.latest && <PlatformResumeLatestLabel />}
        </div>
        <PlatformResumeMeta
          resume={resume}
          document={document}
          letters={letters}
        />
      </div>

      <div className="w-32 shrink-0 max-md:hidden">
        <PlatformResumeReadinessLine document={document} />
      </div>

      <div className="relative z-10">
        <PlatformResumeGridItemMenu resume={resume} />
      </div>
    </div>
  );
}
