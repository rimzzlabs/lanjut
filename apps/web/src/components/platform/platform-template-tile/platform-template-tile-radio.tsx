import type { TemplateSummary } from "@lanjut/resume/templates";
import { RadioCard } from "@lanjut/ui/components/radio-card";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateTileLabel } from "./platform-template-tile-label";
import { PlatformTemplateTilePaper } from "./platform-template-tile-paper";

/** A template tile as one radio of a `RadioGroup`, with no card around it. */
export function PlatformTemplateTileRadio(props: {
  template: TemplateSummary;
  preview: ResumePreview;
}) {
  return (
    <RadioCard
      value={props.template.id}
      className="group/tile gap-2.5 rounded-md border-0 hover:border-0 focus-visible:ring-0 data-checked:ring-0"
    >
      <PlatformTemplateTilePaper
        template={props.template.id}
        preview={props.preview}
      />
      <PlatformTemplateTileLabel
        name={props.template.name}
        description={props.template.description}
      />
    </RadioCard>
  );
}
