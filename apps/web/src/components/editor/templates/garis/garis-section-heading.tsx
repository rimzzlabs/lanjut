import { ResumeField } from "../../resume-field";
import { ResumeHeading } from "../../resume-heading";

interface GarisSectionHeadingProps {
  title: string;
}

export function GarisSectionHeading(props: GarisSectionHeadingProps) {
  return (
    <div className="flex items-center gap-3">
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
