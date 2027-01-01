import type { Resume, ResumeIndexEntry } from "@lanjut/resume";
import { templateNameOf } from "@lanjut/resume/templates";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { useFormatter, useTranslations } from "use-intl";

interface PlatformResumeMetaProps {
  resume: ResumeIndexEntry;
  document: Pick<Resume, "templateId"> | null;
  /** How many cover letters it has. None is not worth a word. */
  letters?: number;
  className?: string;
}

/**
 * The template name, once the document loads, the letters, and the last edit.
 * It wraps like text, because a narrow card has no room for all three on one
 * line. The no-break space keeps each dot at the end of a line, and the edit
 * moves to the next line as one block.
 */
export function PlatformResumeMeta(props: PlatformResumeMetaProps) {
  const t = useTranslations("platform.grid");
  const formatter = useFormatter();
  const letters = props.letters ?? 0;
  const updatedAt = new Date(props.resume.updatedAt);

  return (
    <p
      className={cn(
        "min-w-0 text-xs wrap-break-word text-muted-foreground",
        props.className,
      )}
    >
      {props.document && (
        <>
          {templateNameOf(props.document.templateId)}
          <MetaDot />
        </>
      )}
      {letters > 0 && (
        <>
          {t("letters", { count: letters })}
          <MetaDot />
        </>
      )}
      <span className="inline-block">
        {t("edited")}{" "}
        <Tooltip>
          <TooltipTrigger render={<time dateTime={props.resume.updatedAt} />}>
            {formatter.relativeTime(updatedAt, Date.now())}
          </TooltipTrigger>

          <TooltipContent>
            {formatter.dateTime(updatedAt, {
              weekday: "short",
              day: "2-digit",
              month: "short",
              year: "numeric",
            })}
          </TooltipContent>
        </Tooltip>
      </span>
    </p>
  );
}

function MetaDot() {
  return <span aria-hidden>{"\u00a0· "}</span>;
}
