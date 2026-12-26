import type { MatchReport } from "@lanjut/resume/match";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { TrackerMatchTerms } from "./tracker-match-terms";
import { TrackerScoreRing } from "./tracker-score-ring";
import type { ApplicationMatch } from "./use-application-match";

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
    <div className="flex flex-col gap-6">
      <div className="flex items-center gap-5">
        <TrackerScoreRing
          score={report.score}
          label={t("scoreLabel", { score: report.score })}
        />
        <p className="max-w-xs text-sm text-muted-foreground">
          {A.isEmpty(report.missing) ? t("allFound") : t("description")}
        </p>
      </div>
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
    <div className="flex items-center gap-5">
      <Skeleton className="size-20 rounded-full" />
      <Skeleton className="h-4 flex-1" />
    </div>
  );
}

/** The keyword match of the linked résumé against the pasted posting. */
export function TrackerMatch(props: { match: ApplicationMatch }) {
  const t = useTranslations("tracker.match");
  const match = props.match;

  return (
    <section aria-label={t("title")} className="flex flex-col gap-3">
      {match.kind === "loading" && <TrackerMatchLoading />}
      {match.kind === "report" && <TrackerMatchReport report={match.report} />}
      {match.kind !== "loading" && match.kind !== "report" && (
        <p className="rounded-lg bg-muted/60 px-4 py-3 text-sm text-muted-foreground">
          {t(NOTICE_KEYS[match.kind])}
        </p>
      )}
    </section>
  );
}
