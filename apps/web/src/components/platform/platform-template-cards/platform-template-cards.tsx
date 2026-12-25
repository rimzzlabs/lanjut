import type { TemplateId, TemplateSummary } from "@lanjut/resume/templates";
import { useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplateCard } from "./platform-template-card";

interface PlatformTemplateCardsProps {
  templates: ReadonlyArray<TemplateSummary>;
  preview: ResumePreview;
  onOpen: (template: TemplateId) => void;
}

/** Below `lg`: the templates as cards. A card opens its preview in a drawer. */
export function PlatformTemplateCards(props: PlatformTemplateCardsProps) {
  const t = useTranslations("platform.templates");

  return (
    <ul
      id="tour-template-list"
      aria-label={t("listLabel")}
      className="grid grid-cols-2 gap-x-4 gap-y-6 sm:grid-cols-3 sm:gap-x-5"
    >
      {props.templates.map((template, index) => (
        <li key={template.id}>
          <PlatformTemplateCard
            id={index === 0 ? "tour-template-try" : undefined}
            template={template}
            preview={props.preview}
            onOpen={() => props.onOpen(template.id)}
          />
        </li>
      ))}
    </ul>
  );
}
