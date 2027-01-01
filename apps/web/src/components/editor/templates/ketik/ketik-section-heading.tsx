import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface KetikSectionHeadingProps {
  title: string;
}

export function KetikSectionHeading(props: KetikSectionHeadingProps) {
  return (
    <ResumeHeading
      level={2}
      className="resume-rule border-b border-dashed border-muted-foreground/50 pb-1 font-mono resume-title-xs font-bold uppercase"
    >
      <ResumeField part="heading">{props.title}</ResumeField>
    </ResumeHeading>
  );
}
