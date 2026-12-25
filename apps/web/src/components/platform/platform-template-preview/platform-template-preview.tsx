import type { TemplateSummary } from "@lanjut/resume/templates";
import { AnimatePresence } from "motion/react";
import { useTranslations } from "use-intl";
import { EditorPreviewSkeleton } from "@/components/editor/editor-preview-skeleton";
import { ResumeDocument } from "@/components/editor/resume-document";
import type { ResumePreview } from "@/components/editor/resume-preview";
import { PlatformTemplatePreviewFade } from "./platform-template-preview-fade";

interface PlatformTemplatePreviewProps {
  template: TemplateSummary;
  preview: ResumePreview | null;
  /** Names the template for screen readers. A drawer leaves it to its own title. */
  heading?: boolean;
}

/**
 * The chosen template at full size, every page, on the sample or on a saved
 * résumé. The name shows on the tile and on the Use button. The controls live in the bar at the
 * bottom of the page or the drawer. The pages are a picture only, so their
 * links stay out of the tab order.
 */
export function PlatformTemplatePreview(props: PlatformTemplatePreviewProps) {
  const t = useTranslations("platform.templates");

  return (
    <section
      aria-label={t("previewLabel", { name: props.template.name })}
      className="flex min-w-0 flex-col"
    >
      {props.heading && <h2 className="sr-only">{props.template.name}</h2>}

      <div
        role="img"
        aria-label={t("previewLabel", { name: props.template.name })}
        data-paper-desk
      >
        <AnimatePresence initial={false} mode="wait">
          {props.preview && (
            <PlatformTemplatePreviewFade key={props.template.id}>
              <div inert data-template={props.template.id}>
                <ResumeDocument
                  resume={props.preview}
                  template={props.template.id}
                />
              </div>
            </PlatformTemplatePreviewFade>
          )}
        </AnimatePresence>
        {!props.preview && <EditorPreviewSkeleton />}
      </div>
    </section>
  );
}
