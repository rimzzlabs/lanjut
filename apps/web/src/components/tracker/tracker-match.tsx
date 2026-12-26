import type { MatchReport } from "@lanjut/resume/match";
import { ProgressRing } from "@lanjut/ui/components/progress-ring";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { TrackerMatchTerms } from "./tracker-match-terms";
import { useApplicationMatch } from "./use-application-match";

const NOTICE_KEYS = {
  "no-resume": "noResume",
  "resume-gone": "resumeGone",
  "no-posting": "noPosting",
  "no-words": "noWords",
} as const;

function TrackerMatchReport(props: { report: MatchReport }) {
  const t = useTranslations("tracker.match");
  const report = props.report;

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center gap-4">
        <ProgressRing
          value={report.score}
          aria-label={t("scoreLabel", { score: report.score })}
        >
          <span className="text-sm font-semibold tabular-nums">
            {report.score}%
          </span>
        </ProgressRing>
        <p className="text-sm text-muted-foreground">{t("description")}</p>
      </div>
      {A.isEmpty(report.missing) && <p className="text-sm">{t("allFound")}</p>}
      <TrackerMatchTerms
        label={t("missing", { count: A.length(report.missing) })}
        terms={report.missing}
        variant="outline"
      />
      <TrackerMatchTerms
        label={t("matched", { count: A.length(report.matched) })}
        terms={report.matched}
        variant="secondary"
      />
    </div>
  );
}

function TrackerMatchLoading() {
  return (
    <div className="flex items-center gap-4">
      <Skeleton className="size-16 rounded-full" />
      <Skeleton className="h-4 flex-1" />
    </div>
  );
}

/** The keyword match of the linked résumé against the pasted posting. */
export function TrackerMatch(props: { resumeId: string; postingText: string }) {
  const t = useTranslations("tracker.match");
  const resumeId = S.isEmpty(props.resumeId) ? undefined : props.resumeId;
  const match = useApplicationMatch(resumeId, props.postingText);

  return (
    <section
      aria-label={t("title")}
      className="flex flex-col gap-3 rounded-xl border bg-muted/30 p-4"
    >
      <h3 className="text-sm font-medium">{t("title")}</h3>
      {match.kind === "loading" && <TrackerMatchLoading />}
      {match.kind === "report" && <TrackerMatchReport report={match.report} />}
      {match.kind !== "loading" && match.kind !== "report" && (
        <p className="text-sm text-muted-foreground">
          {t(NOTICE_KEYS[match.kind])}
        </p>
      )}
    </section>
  );
}
