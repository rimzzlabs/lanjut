import { ResumeField } from "./resume-field";
import type { SkillItemView } from "./resume-preview";

export function ResumeSkillItem(props: SkillItemView) {
  return (
    <li className="flex items-baseline justify-between gap-4 resume-body-xs">
      <span className="font-semibold">
        <ResumeField part="itemName" itemId={props.id}>
          {props.name}
        </ResumeField>
      </span>
      {props.proficiency && (
        <span className="text-muted-foreground">{props.proficiency}</span>
      )}
    </li>
  );
}
