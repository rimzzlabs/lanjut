import { SORTED_TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { RadioGroup } from "@lanjut/ui/components/radio-group";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateTileRadio } from "../platform-template-tile/platform-template-tile-radio";

interface PlatformResumeCreateTemplateGridProps {
  value: TemplateId;
  onValueChange: (template: TemplateId) => void;
  preview: ResumePreview;
  label: string;
}

/**
 * From the `lg` breakpoint: the templates as small pages on the desk, beside
 * the large preview, so the person browses and reads the detail at once. The
 * arrow keys move the choice, and the preview follows it.
 */
export function PlatformResumeCreateTemplateGrid(
  props: PlatformResumeCreateTemplateGridProps,
) {
  return (
    <RadioGroup
      aria-label={props.label}
      value={props.value}
      onValueChange={(value) => props.onValueChange(value as TemplateId)}
      className="grid grid-cols-2 gap-x-5 gap-y-6"
    >
      {SORTED_TEMPLATES.map((template) => (
        <PlatformTemplateTileRadio
          key={template.id}
          value={template.id}
          layout={template.id}
          name={template.name}
          description={template.description}
          preview={props.preview}
        />
      ))}
    </RadioGroup>
  );
}
