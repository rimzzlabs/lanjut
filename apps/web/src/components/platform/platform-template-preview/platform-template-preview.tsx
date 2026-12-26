import { AnimatePresence } from "motion/react";
import { useTranslations } from "use-intl";
import { EditorPreviewSkeleton } from "@/components/editor/editor-preview-skeleton";
import { ResumeDocument } from "@/components/editor/resume-document";
import type { ResumePreview } from "@/components/editor/resume-preview";
import type { GalleryPreset } from "../platform-template-gallery/platform-template-gallery-item";
import { PlatformTemplatePreviewFade } from "./platform-template-preview-fade";

interface PlatformTemplatePreviewProps {
  item: GalleryPreset;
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
      aria-label={t("previewLabel", { name: props.item.name })}
      className="flex min-w-0 flex-col"
    >
      {props.heading && <h2 className="sr-only">{props.item.name}</h2>}

      <div
        role="img"
        aria-label={t("previewLabel", { name: props.item.name })}
        data-paper-desk
      >
        <AnimatePresence initial={false} mode="wait">
          {props.preview && (
            <PlatformTemplatePreviewFade key={props.item.preset.id}>
              <div inert data-template={props.item.preset.layout}>
                <ResumeDocument
                  resume={props.preview}
                  template={props.item.preset.layout}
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
