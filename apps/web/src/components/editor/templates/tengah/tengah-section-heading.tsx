import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface TengahSectionHeadingProps {
  title: string;
}

export function TengahSectionHeading(props: TengahSectionHeadingProps) {
  return (
    <div className="flex items-center gap-3">
      <span className="resume-rule flex-1 border-t border-muted-foreground/40" />
      <ResumeHeading
        level={2}
        className="shrink-0 resume-title-xs font-semibold uppercase tracking-[0.14em]"
      >
        <ResumeField part="heading">{props.title}</ResumeField>
      </ResumeHeading>
      <span className="resume-rule flex-1 border-t border-muted-foreground/40" />
    </div>
  );
}
