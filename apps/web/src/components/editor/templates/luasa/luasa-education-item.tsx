import { ResumeDates } from "../../resume-dates";
import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";
import { ResumeLocation } from "../../resume-location";

import type { EducationItemView } from "../../resume-preview";
import { ResumeRichText } from "../../resume-rich-text";

export function LuasaEducationItem(props: EducationItemView) {
  return (
    <ResumeArticle className="resume-rule border-l-2 border-foreground/30 pl-4">
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading
          level={3}
          className="resume-body-xs uppercase tracking-wide"
        >
          <ResumeField part="title">{props.degree}</ResumeField>
        </ResumeHeading>
        <span className="shrink-0 resume-body-xs text-muted-foreground">
          <ResumeDates startDate={props.startDate} endDate={props.endDate} />
        </span>
      </div>
      <p className="resume-body-xs italic text-muted-foreground">
        <ResumeField part="subtitle">{props.institution}</ResumeField>
        <ResumeLocation subject={props.institution} location={props.location} />
      </p>
      <ResumeRichText blocks={props.details} className="mt-1" />
    </ResumeArticle>
  );
}
