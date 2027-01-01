import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface MesinSectionHeadingProps {
  title: string;
}

export function MesinSectionHeading(props: MesinSectionHeadingProps) {
  return (
    <ResumeHeading
      level={2}
      className="font-mono resume-title-sm font-bold uppercase underline"
    >
      <ResumeField part="heading">{props.title}</ResumeField>
    </ResumeHeading>
  );
}
