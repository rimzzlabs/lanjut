import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { resolveTemplateId } from "@lanjut/resume/templates";
import { useMemo } from "react";
import { PlatformPaperSkeleton } from "@/components/platform/platform-paper-skeleton";
import { PlatformResumeMeta } from "@/components/platform/platform-resume-meta";
import { PlatformResumePaper } from "@/components/platform/platform-resume-paper";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { useLetterDocument } from "@/hooks/use-letter-document";
import { useLetterName } from "@/hooks/use-letter-name";
import { Link } from "@/i18n/navigation";
import { letterHref } from "@/lib/routes";
import { LetterItemMenu } from "./letter-item-menu";
import { LetterThumbnail } from "./letter-thumbnail";
import { letterToPreview } from "./letter-to-preview";

/** One letter as its first page, with its name and the facts under it. */
export function LetterGridItem(props: { letter: LetterIndexEntry }) {
  const { letter } = props;
  const nameOf = useLetterName();
  const document = useLetterDocument(letter.id, letter.updatedAt);
  const preview = useMemo(
    () => (document ? letterToPreview(document) : null),
    [document],
  );

  return (
    <article className="group/card relative flex h-full flex-col gap-4 rounded-[3px] outline-offset-4 has-focus-visible:outline-2 has-focus-visible:outline-ring">
      <PlatformResumePaper>
        {preview && (
          <LetterThumbnail
            letter={preview}
            template={resolveTemplateId(document?.templateId ?? "")}
          />
        )}
        {!preview && <PlatformPaperSkeleton />}
      </PlatformResumePaper>

      <div className="flex items-start gap-1">
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <h3 className="min-w-0 text-sm font-medium">
            <Link
              href={letterHref(letter)}
              className="block min-w-0 outline-none after:absolute after:inset-0"
            >
              <TruncatedLabel text={nameOf(letter)} />
            </Link>
          </h3>
          <PlatformResumeMeta resume={letter} document={null} />
        </div>
        <div className="relative z-10 -mt-1.5 -mr-1.5">
          <LetterItemMenu letter={letter} withDuplicate />
        </div>
      </div>
    </article>
  );
}
