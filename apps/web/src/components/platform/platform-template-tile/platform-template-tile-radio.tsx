import type { TemplateId } from "@lanjut/resume/templates";
import { RadioCard } from "@lanjut/ui/components/radio-card";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateTileLabel } from "./platform-template-tile-label";
import { PlatformTemplateTilePaper } from "./platform-template-tile-paper";

/** A template tile as one radio of a `RadioGroup`, with no card around it. */
export function PlatformTemplateTileRadio(props: {
  value: string;
  layout: TemplateId;
  name: string;
  description?: string;
  preview: ResumePreview;
}) {
  return (
    <RadioCard
      value={props.value}
      className="group/tile gap-2.5 rounded-md border-0 hover:border-0 focus-visible:ring-0 data-checked:ring-0"
    >
      <PlatformTemplateTilePaper
        template={props.layout}
        preview={props.preview}
      />
      <PlatformTemplateTileLabel
        name={props.name}
        description={props.description}
      />
    </RadioCard>
  );
}
