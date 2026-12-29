import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";

import type { CertificateItemView } from "../../resume-preview";

export function KetikCertificateItem(props: CertificateItemView) {
  return (
    <ResumeArticle>
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading level={3} className="font-mono resume-body-xs font-bold">
          <ResumeField part="title" href={props.href} className="underline">
            {props.title}
          </ResumeField>
        </ResumeHeading>
        {(props.startDate || props.endDate) && (
          <span className="shrink-0 font-mono text-[0.6875rem] text-muted-foreground">
            {props.startDate} – {props.endDate}
          </span>
        )}
      </div>
      <p className="resume-body-xs text-muted-foreground">
        <ResumeField part="subtitle">{props.issuer}</ResumeField>
      </p>
    </ResumeArticle>
  );
}
