import { ResumeDates } from "../../resume-dates";
import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";
import { ResumeLocation } from "../../resume-location";
import type { ExperienceItemView } from "../../resume-preview";
import { ResumeRichText } from "../../resume-rich-text";

export function TegasExperienceItem(props: ExperienceItemView) {
  return (
    <ResumeArticle>
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading
          level={3}
          className="font-serif resume-body-sm font-bold"
        >
          <ResumeField part="title" href={props.roleHref} className="underline">
            {props.role}
          </ResumeField>
        </ResumeHeading>
        <span className="shrink-0 resume-body-xs font-semibold text-muted-foreground">
          <ResumeDates startDate={props.startDate} endDate={props.endDate} />
        </span>
      </div>
      <p className="resume-body-xs font-semibold text-muted-foreground">
        <ResumeField
          part="subtitle"
          href={props.companyHref}
          className="underline"
        >
          {props.company}
        </ResumeField>
        <ResumeLocation subject={props.company} location={props.location} />
      </p>

      {Boolean(props.companyContext) && (
        <p className="resume-body-xs text-muted-foreground">
          <ResumeField part="context">{props.companyContext}</ResumeField>
        </p>
      )}

      <ResumeRichText blocks={props.description} className="mt-1" />
    </ResumeArticle>
  );
}
