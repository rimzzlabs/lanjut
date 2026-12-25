import type { TemplateSummary } from "@lanjut/resume/templates";
import { useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateTileLabel } from "../platform-template-tile/platform-template-tile-label";
import { PlatformTemplateTilePaper } from "../platform-template-tile/platform-template-tile-paper";

interface PlatformTemplateCardProps {
  id: string | undefined;
  template: TemplateSummary;
  preview: ResumePreview;
  onOpen: () => void;
}

/** Below `lg`: a template tile that opens its preview in a drawer. */
export function PlatformTemplateCard(props: PlatformTemplateCardProps) {
  const t = useTranslations("platform.templates");

  return (
    <button
      id={props.id}
      type="button"
      aria-label={t("previewLabel", { name: props.template.name })}
      onClick={props.onOpen}
      className="group/tile flex h-full w-full cursor-pointer flex-col gap-2.5 rounded-md text-left outline-none"
    >
      <PlatformTemplateTilePaper
        template={props.template.id}
        preview={props.preview}
      />
      <PlatformTemplateTileLabel
        name={props.template.name}
        description={props.template.description}
      />
    </button>
  );
}
