import { SORTED_TEMPLATES } from "@lanjut/resume/templates";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useSelectedTemplate } from "@/hooks/use-template-search";
import { EditorPreviewSkeleton } from "../editor/editor-preview-skeleton";
import { PlatformPageScroll } from "./platform-page-scroll";
import { PlatformTemplateTileSkeleton } from "./platform-template-tile/platform-template-tile-skeleton";

/**
 * The template page while its code loads. The names and the descriptions
 * (for screen readers) are real, in the order the page will show;
 * only the pictures of the templates wait, as white paper. From `lg` it fills
 * the track: the small pages beside the chosen template, over the bar. Below
 * `lg` the tiles scroll as a page. CSS picks the layout, so the static shell
 * shows the right one before any script runs.
 */
export function PlatformTemplatesSkeleton() {
  const t = useTranslations("platform");
  const [selectedId] = useSelectedTemplate();
  const templates = A.map(SORTED_TEMPLATES, (template) => ({
    ...template,
    description: t(`templates.descriptions.${template.id}`),
  }));

  return (
    <>
      <div className="grid min-h-0 grid-rows-[minmax(0,1fr)] lg:hidden">
        <PlatformPageScroll>
          <h1 className="sr-only">{t("templates.heading")}</h1>
          <ul className="grid grid-cols-2 gap-x-4 gap-y-6 sm:grid-cols-3 sm:gap-x-5">
            {templates.map((template) => (
              <li key={template.id}>
                <PlatformTemplateTileSkeleton
                  name={template.name}
                  description={template.description}
                />
              </li>
            ))}
          </ul>
        </PlatformPageScroll>
      </div>

      <div className="hidden min-h-0 grid-rows-[minmax(0,1fr)_auto] lg:grid">
        <h1 className="sr-only">{t("templates.heading")}</h1>
        <div className="grid min-h-0 grid-cols-[clamp(17rem,34%,28rem)_minmax(0,1fr)]">
          <ul className="grid min-h-0 grid-cols-2 content-start gap-x-5 gap-y-6 overflow-hidden p-8 pr-4">
            {templates.map((template) => (
              <li key={template.id}>
                <PlatformTemplateTileSkeleton
                  name={template.name}
                  description={template.description}
                  checked={template.id === selectedId}
                />
              </li>
            ))}
          </ul>
          <div data-paper-desk className="min-h-0 overflow-hidden p-8 pl-4">
            <EditorPreviewSkeleton />
          </div>
        </div>

        <div className="flex items-center justify-between gap-4 border-t bg-background px-8 py-3">
          <div className="flex items-center gap-2">
            <span className="text-sm text-muted-foreground">
              {t("templates.previewWith")}
            </span>
            <Skeleton className="h-9 w-36" />
          </div>
          <Skeleton className="h-9 w-32" />
        </div>
      </div>
    </>
  );
}
