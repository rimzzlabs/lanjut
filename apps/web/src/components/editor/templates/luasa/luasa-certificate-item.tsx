import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";

import type { CertificateItemView } from "../../resume-preview";

export function LuasaCertificateItem(props: CertificateItemView) {
  return (
    <ResumeArticle className="resume-rule border-l-2 border-foreground/30 pl-4">
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading
          level={3}
          className="resume-body-xs uppercase tracking-wide"
        >
          <ResumeField part="title" href={props.href} className="underline">
            {props.title}
          </ResumeField>
        </ResumeHeading>
        {(props.startDate || props.endDate) && (
          <span className="shrink-0 resume-body-xs text-muted-foreground">
            {props.startDate} – {props.endDate}
          </span>
        )}
      </div>
      <p className="resume-body-xs italic text-muted-foreground">
        <ResumeField part="subtitle">{props.issuer}</ResumeField>
      </p>
    </ResumeArticle>
  );
}
