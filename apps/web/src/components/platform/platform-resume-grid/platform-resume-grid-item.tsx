import type { ResumeIndexEntry } from "@lanjut/resume";
import { useResumeDocument } from "@/hooks/use-resume-document";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { Link } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { TruncatedLabel } from "../../shared/truncated-label";
import { PlatformResumeLatestLabel } from "../platform-resume-latest-label";
import { PlatformResumeMeta } from "../platform-resume-meta";
import { PlatformResumePaper } from "../platform-resume-paper";
import { PlatformResumeReadinessLine } from "../platform-resume-readiness";
import { PlatformResumeSheet } from "../platform-resume-sheet";
import { PlatformResumeGridItemMenu } from "./platform-resume-grid-item-menu";

interface PlatformResumeGridItemProps {
  resume: ResumeIndexEntry;
  /** The résumé edited last. */
  latest: boolean;
}

/**
 * One résumé as its first page, with the title and facts under it and no card
 * around them. The title link stretches over the whole item; only the menu
 * sits above it.
 */
export function PlatformResumeGridItem(props: PlatformResumeGridItemProps) {
  const { resume } = props;
  const document = useResumeDocument(resume.id, resume.updatedAt);
  const { length: letters } = useResumeLetters(resume.id);

  return (
    <article className="group/card relative flex h-full flex-col gap-4 rounded-[3px] outline-offset-4 has-focus-visible:outline-2 has-focus-visible:outline-ring">
      <PlatformResumePaper>
        <PlatformResumeSheet document={document} />
      </PlatformResumePaper>

      <div className="flex items-start gap-1">
        <div className="@container/facts flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex min-w-0 flex-col items-start gap-x-2 gap-y-0.5 @min-[14rem]/facts:flex-row @min-[14rem]/facts:items-center">
            <h3 className="max-w-full min-w-0 text-sm font-medium">
              <Link
                href={editorHref(resume.id)}
                className="block min-w-0 outline-none after:absolute after:inset-0"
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
          <PlatformResumeReadinessLine document={document} />
        </div>
        <div className="relative z-10 -mt-1.5 -mr-1.5">
          <PlatformResumeGridItemMenu resume={resume} />
        </div>
      </div>
    </article>
  );
}
