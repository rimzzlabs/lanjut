import type { Resume } from "@lanjut/resume";
import { measureReadiness } from "@lanjut/resume/readiness";
import { ProgressRing } from "@lanjut/ui/components/progress-ring";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { useMemo } from "react";
import { useTranslations } from "use-intl";

function useDocumentReadiness(document: Resume | null) {
  return useMemo(
    () => (document ? measureReadiness(document) : null),
    [document],
  );
}

/**
 * How ready a résumé is to send, as a small ring and "60% ready": the same
 * checks as the editor's readiness bar.
 */
export function PlatformResumeReadinessLine(props: {
  document: Resume | null;
}) {
  const t = useTranslations("platform.library");
  const tr = useTranslations("editor.readiness");
  const readiness = useDocumentReadiness(props.document);

  if (!readiness) return <PlatformResumeReadinessLineSkeleton />;
  const ready = readiness.percent === 100;

  return (
    <div className="flex items-center gap-1.5 text-xs text-muted-foreground">
      <ProgressRing
        value={readiness.percent}
        aria-label={t("readiness")}
        className="size-4"
      />
      {ready ? tr("ready") : tr("percent", { percent: readiness.percent })}
    </div>
  );
}

export function PlatformResumeReadinessLineSkeleton() {
  return (
    <div className="flex items-center gap-1.5">
      <Skeleton className="size-4 rounded-full" />
      <Skeleton className="h-3 w-16" />
    </div>
  );
}
