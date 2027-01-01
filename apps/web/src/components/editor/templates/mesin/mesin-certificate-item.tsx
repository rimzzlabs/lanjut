import { ResumeField } from "../../resume-field";
import { ResumeArticle, ResumeHeading } from "../../resume-heading";
import type { CertificateItemView } from "../../resume-preview";

export function MesinCertificateItem(props: CertificateItemView) {
  return (
    <ResumeArticle className="font-serif">
      <div className="flex items-baseline justify-between gap-4">
        <ResumeHeading level={3} className="font-mono resume-body-sm font-bold">
          <ResumeField part="title" href={props.href} className="underline">
            {props.title}
          </ResumeField>
        </ResumeHeading>
        {(props.startDate || props.endDate) && (
          <span className="shrink-0 font-mono resume-body-xs">
            {props.startDate} – {props.endDate}
          </span>
        )}
      </div>
      <p className="resume-body-xs">
        <ResumeField part="subtitle">{props.issuer}</ResumeField>
      </p>
    </ResumeArticle>
  );
}
