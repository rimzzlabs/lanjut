import { ResumeDates } from "./resume-dates";
import { ResumeField } from "./resume-field";
import { ResumeArticle, ResumeHeading } from "./resume-heading";
import { ResumeLocation } from "./resume-location";
import type { EducationItemView } from "./resume-preview";
import { ResumeRichText } from "./resume-rich-text";

export function ResumeEducationItem(props: EducationItemView) {
  return (
    <ResumeArticle>
      <div className="flex items-baseline justify-between gap-4 pb-1">
        <ResumeHeading level={3} className="resume-body-xs font-semibold">
          <ResumeField part="title">{props.degree}</ResumeField>
        </ResumeHeading>
        <span className="shrink-0 resume-body-xs text-muted-foreground">
          <ResumeDates
            startDate={props.startDate}
            endDate={props.endDate}
            separator="-"
          />
        </span>
      </div>
      <p className="resume-body-xs text-muted-foreground">
        <ResumeField part="subtitle">{props.institution}</ResumeField>
        <ResumeLocation subject={props.institution} location={props.location} />
      </p>
      <ResumeRichText blocks={props.details} className="mt-1" />
    </ResumeArticle>
  );
}
