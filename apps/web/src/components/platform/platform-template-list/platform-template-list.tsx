import type { TemplateId, TemplateSummary } from "@lanjut/resume/templates";
import { RadioGroup } from "@lanjut/ui/components/radio-group";
import { useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateTileRadio } from "../platform-template-tile/platform-template-tile-radio";

interface PlatformTemplateListProps {
  templates: ReadonlyArray<TemplateSummary>;
  value: TemplateId;
  onValueChange: (template: TemplateId) => void;
  preview: ResumePreview;
}

/**
 * From `lg`: the templates as one choice, small pages in two columns beside
 * the preview. The arrow keys move the choice, and the preview follows it.
 */
export function PlatformTemplateList(props: PlatformTemplateListProps) {
  const t = useTranslations("platform.templates");

  return (
    <RadioGroup
      id="tour-template-list"
      aria-label={t("listLabel")}
      value={props.value}
      onValueChange={(value) => props.onValueChange(value as TemplateId)}
      className="grid grid-cols-2 gap-x-5 gap-y-6"
    >
      {props.templates.map((template) => (
        <PlatformTemplateTileRadio
          key={template.id}
          template={template}
          preview={props.preview}
        />
      ))}
    </RadioGroup>
  );
}
