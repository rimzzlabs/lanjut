import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface JurnalSectionHeadingProps {
  title: string;
}

export function JurnalSectionHeading(props: JurnalSectionHeadingProps) {
  return (
    <ResumeHeading
      level={2}
      className="resume-rule border-b-2 border-foreground pb-0.5 font-serif resume-title-base font-semibold"
    >
      <ResumeField part="heading">{props.title}</ResumeField>
    </ResumeHeading>
  );
}
