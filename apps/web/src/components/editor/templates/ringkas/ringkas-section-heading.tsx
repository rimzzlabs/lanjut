import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface RingkasSectionHeadingProps {
  title: string;
}

export function RingkasSectionHeading(props: RingkasSectionHeadingProps) {
  return (
    <ResumeHeading
      level={2}
      className="resume-title-xs font-bold uppercase tracking-wide text-muted-foreground"
    >
      <ResumeField part="heading">{props.title}</ResumeField>
    </ResumeHeading>
  );
}
