import type { ResumeLanguage } from "@lanjut/resume";
import { SORTED_TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { A, O, pipe } from "@mobily/ts-belt";
import { useMemo, useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import {
  isResumePreviewEmpty,
  resumeToPreview,
} from "@/components/editor/resume-to-preview";
import { samplePreview } from "@/components/editor/sample-preview";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import { MEDIA_LG, useMediaQuery } from "@/hooks/use-media-query";
import { useProfileResumes } from "@/hooks/use-profile-resumes";
import { useResumeDocument } from "@/hooks/use-resume-document";
import { useSelectedTemplate } from "@/hooks/use-template-search";
import { PlatformPageScroll } from "./platform-page-scroll";
import { PlatformTemplateCards } from "./platform-template-cards/platform-template-cards";
import { PlatformTemplateDrawer } from "./platform-template-drawer";
import { PlatformTemplateList } from "./platform-template-list/platform-template-list";
import { PlatformTemplateControls } from "./platform-template-preview/platform-template-controls";
import { PlatformTemplatePreview } from "./platform-template-preview/platform-template-preview";
import { SAMPLE_SOURCE } from "./platform-template-preview/platform-template-preview-source";

/**
 * Pick a template, then see it at full size on the sample or on one of your
 * own résumés. From `lg` the page fills its track, as the editor does: the
 * small pages and the preview scroll on their own, side by side, over one bar
 * of controls. Below `lg` the tiles scroll as a page, and a tile opens its
 * preview in a drawer with the same bar.
 */
export function PlatformTemplateBrowser() {
  useHydrateResumeLibrary();
  const t = useTranslations("platform.templates");
  const sample = samplePreview(useLocale() as ResumeLanguage);
  const wide = useMediaQuery(MEDIA_LG);
  const [templateId, setTemplateId] = useSelectedTemplate();
  const [source, setSource] = useState(SAMPLE_SOURCE);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const index = useProfileResumes();
  const target = pipe(
    index,
    A.find((resume) => resume.id === source),
  );
  const document = useResumeDocument(
    O.mapWithDefault(target, "", (resume) => resume.id),
    O.mapWithDefault(target, "", (resume) => resume.updatedAt),
  );
  const preview = useMemo(() => {
    if (O.isNone(target)) return sample;
    if (!document) return null;
    return resumeToPreview(document);
  }, [target, document, sample]);
  // Tiles of a blank résumé would all look the same, so they keep the sample.
  const tilePreview =
    preview && !isResumePreviewEmpty(preview) ? preview : sample;

  const templates = A.map(SORTED_TEMPLATES, (template) => ({
    ...template,
    description: t(`descriptions.${template.id}`),
  }));
  const selected = A.find(templates, (template) => template.id === templateId);

  if (O.isNone(selected)) return null;

  const controlsProps = {
    template: selected,
    source: O.isNone(target) ? SAMPLE_SOURCE : source,
    onSourceChange: setSource,
    resumes: index,
    target: O.toUndefined(target),
    document,
  };

  if (!wide) {
    return (
      <PlatformPageScroll>
        <h1 className="sr-only">{t("heading")}</h1>
        <PlatformTemplateCards
          templates={templates}
          preview={tilePreview}
          onOpen={(id: TemplateId) => {
            void setTemplateId(id);
            setDrawerOpen(true);
          }}
        />
        <PlatformTemplateDrawer
          open={drawerOpen}
          onOpenChange={setDrawerOpen}
          preview={preview}
          {...controlsProps}
        />
      </PlatformPageScroll>
    );
  }

  return (
    <div className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto]">
      <h1 className="sr-only">{t("heading")}</h1>
      <div className="grid min-h-0 grid-cols-[clamp(17rem,34%,28rem)_minmax(0,1fr)]">
        <ScrollArea className="min-h-0">
          <div className="p-8 pr-4">
            <PlatformTemplateList
              templates={templates}
              value={templateId}
              onValueChange={setTemplateId}
              preview={tilePreview}
            />
          </div>
        </ScrollArea>

        <ScrollArea className="min-h-0">
          <div className="p-8 pl-4">
            <PlatformTemplatePreview
              heading
              template={selected}
              preview={preview}
            />
          </div>
        </ScrollArea>
      </div>

      <div className="border-t bg-background px-8 py-3">
        <PlatformTemplateControls {...controlsProps} />
      </div>
    </div>
  );
}
