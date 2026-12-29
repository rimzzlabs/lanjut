import { ResumeDates } from "../../resume-dates";
import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";
import { ResumeLocation } from "../../resume-location";
import type { EducationItemView } from "../../resume-preview";
import { ResumeRichText } from "../../resume-rich-text";

export function TegasEducationItem(props: EducationItemView) {
  return (
    <ResumeArticle>
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading
          level={3}
          className="font-serif resume-body-sm font-bold"
        >
          <ResumeField part="title">{props.degree}</ResumeField>
        </ResumeHeading>
        <span className="shrink-0 resume-body-xs font-semibold text-muted-foreground">
          <ResumeDates startDate={props.startDate} endDate={props.endDate} />
        </span>
      </div>
      <p className="resume-body-xs font-semibold text-muted-foreground">
        <ResumeField part="subtitle">{props.institution}</ResumeField>
        <ResumeLocation subject={props.institution} location={props.location} />
      </p>
      <ResumeRichText blocks={props.details} className="mt-1" />
    </ResumeArticle>
  );
}
