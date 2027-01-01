import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface TebalSectionHeadingProps {
  title: string;
}

export function TebalSectionHeading(props: TebalSectionHeadingProps) {
  return (
    <div className="resume-rule border-t-4 border-foreground pt-1">
      <ResumeHeading
        level={2}
        className="resume-title-sm font-extrabold uppercase tracking-wide"
      >
        <ResumeField part="heading">{props.title}</ResumeField>
      </ResumeHeading>
    </div>
  );
}
