import type { Application, ResumeIndexEntry } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { FileTextIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { TrackerCardLinks } from "./tracker-card-links";
import { TrackerCompanyMark } from "./tracker-company-mark";
import { TrackerStageTrack } from "./tracker-stage-track";

interface TrackerCardProps {
  application: Application;
  /** The linked résumé, None when none is linked or it is gone. */
  resume: O.Option<ResumeIndexEntry>;
  onOpen: (id: string) => void;
}

function TrackerCardResume(props: { resume: O.Option<ResumeIndexEntry> }) {
  return O.match(
    props.resume,
    (resume) => (
      <p className="flex min-w-0 items-center gap-1.5 text-sm text-muted-foreground">
        <FileTextIcon className="size-4 shrink-0" />
        <span className="truncate">{resume.title}</span>
      </p>
    ),
    () => null,
  );
}

/**
 * One application, read top to bottom in the order it matters: who, the
 * role, what was sent, then how far it went and how long ago. The role is
 * the card's button, stretched over the whole card; the link shortcuts sit
 * above it.
 */
export function TrackerCard(props: TrackerCardProps) {
  const t = useTranslations("tracker.list");
  const application = props.application;

  return (
    <article className="group relative flex h-full flex-col gap-5 rounded-2xl bg-card p-5 ring-1 ring-foreground/8 transition-[background-color,box-shadow] duration-(--motion-1) hover:bg-muted/30 hover:ring-foreground/15 has-focus-visible:ring-2 has-focus-visible:ring-ring">
      <header className="flex items-center gap-3">
        <TrackerCompanyMark
          company={application.company}
          companyUrl={application.companyUrl}
          className="size-9 rounded-lg text-sm [&_img]:size-5"
        />
        <p className="min-w-0 flex-1 truncate text-sm font-medium text-muted-foreground">
          {application.company}
        </p>
        <TrackerCardLinks application={application} />
      </header>
      <div className="flex min-w-0 flex-col gap-1.5">
        <h3 className="font-brand text-xl leading-tight font-bold tracking-[-0.02em]">
          <button
            type="button"
            onClick={() => props.onOpen(application.id)}
            aria-label={t("open", {
              role: application.role,
              company: application.company,
            })}
            className="line-clamp-2 text-left outline-none after:absolute after:inset-0 after:rounded-2xl"
          >
            {application.role}
          </button>
        </h3>
        <TrackerCardResume resume={props.resume} />
      </div>
      <div className="mt-auto">
        <TrackerStageTrack application={application} />
      </div>
    </article>
  );
}
