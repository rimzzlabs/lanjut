import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface PolosSectionHeadingProps {
  title: string;
}

export function PolosSectionHeading(props: PolosSectionHeadingProps) {
  return (
    <ResumeHeading
      level={2}
      className="resume-rule border-b border-foreground pb-0.5 resume-title-sm font-bold uppercase"
    >
      <ResumeField part="heading">{props.title}</ResumeField>
    </ResumeHeading>
  );
}
