import type { Application, ResumeIndexEntry } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { useFormatter, useTranslations } from "use-intl";
import { TrackerStageBadge } from "./tracker-stage-badge";

interface TrackerListItemProps {
  application: Application;
  /** The linked résumé, None when none is linked or it is gone. */
  resume: O.Option<ResumeIndexEntry>;
  onOpen: (id: string) => void;
}

function TrackerResumeLabel(props: {
  application: Application;
  resume: O.Option<ResumeIndexEntry>;
}) {
  const t = useTranslations("tracker.list");
  if (props.application.resumeId === undefined) return t("noResume");
  return O.mapWithDefault(
    props.resume,
    t("resumeDeleted"),
    (resume) => resume.title,
  );
}

function TrackerDate(props: { application: Application }) {
  const t = useTranslations("tracker.list");
  const formatter = useFormatter();
  const iso = props.application.appliedAt ?? props.application.createdAt;
  const date = formatter.dateTime(new Date(iso), { dateStyle: "medium" });
  const label = props.application.appliedAt ? "applied" : "added";

  return <time dateTime={iso}>{t(label, { date })}</time>;
}

export function TrackerListItem(props: TrackerListItemProps) {
  const application = props.application;

  return (
    <li>
      <button
        type="button"
        onClick={() => props.onOpen(application.id)}
        className="flex w-full items-center gap-4 rounded-xl border bg-card p-4 text-left transition-colors hover:bg-muted/50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
      >
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <p className="truncate font-medium">
            {application.role}
            <span className="text-muted-foreground">
              {" "}
              · {application.company}
            </span>
          </p>
          <p className="flex min-w-0 items-center gap-1.5 text-xs text-muted-foreground">
            <span className="truncate">
              <TrackerResumeLabel
                application={application}
                resume={props.resume}
              />
            </span>
            <span aria-hidden>·</span>
            <span className="shrink-0">
              <TrackerDate application={application} />
            </span>
          </p>
        </div>
        <TrackerStageBadge stage={application.stage} />
      </button>
    </li>
  );
}
