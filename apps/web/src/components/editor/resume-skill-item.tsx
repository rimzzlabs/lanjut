import { ResumeField, ResumeLevelSlot } from "./resume-field";
import type { SkillItemView } from "./resume-preview";

export function ResumeSkillItem(props: SkillItemView) {
  return (
    <li className="flex items-baseline justify-between gap-4 resume-body-xs">
      <span className="font-semibold">
        <ResumeField part="itemName" itemId={props.id}>
          {props.name}
        </ResumeField>
        {!props.proficiency && <ResumeLevelSlot itemId={props.id} />}
      </span>
      {props.proficiency && (
        <span className="text-muted-foreground">
          <ResumeField part="level" itemId={props.id}>
            {props.proficiency}
          </ResumeField>
        </span>
      )}
    </li>
  );
}
