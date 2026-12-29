import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";

import type { CertificateItemView } from "../../resume-preview";

export function TebalCertificateItem(props: CertificateItemView) {
  return (
    <ResumeArticle>
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading level={3} className="resume-body-sm font-bold">
          <ResumeField part="title" href={props.href} className="underline">
            {props.title}
          </ResumeField>
        </ResumeHeading>
        {(props.startDate || props.endDate) && (
          <span className="shrink-0 resume-body-xs font-semibold text-muted-foreground">
            {props.startDate} – {props.endDate}
          </span>
        )}
      </div>
      <p className="resume-body-xs font-medium text-muted-foreground">
        <ResumeField part="subtitle">{props.issuer}</ResumeField>
      </p>
    </ResumeArticle>
  );
}
