import type { ResumeLanguage } from "@lanjut/resume";
import {
  TEMPLATE_PRESETS,
  type TemplateField,
} from "@lanjut/resume/template-presets";
import { A, O, pipe } from "@mobily/ts-belt";
import { useMemo, useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import type { ResumePreview } from "@/components/editor/resume-preview";
import {
  isResumePreviewEmpty,
  resumeToPreview,
} from "@/components/editor/resume-to-preview";
import {
  presetSamplePreview,
  withPresetLook,
} from "@/components/editor/sample-preview";
import { useHydrateResumeLibrary } from "@/hooks/use-hydrate-resume-library";
import { MEDIA_LG, useMediaQuery } from "@/hooks/use-media-query";
import { usePresetName } from "@/hooks/use-preset-name";
import { useProfileResumes } from "@/hooks/use-profile-resumes";
import { useResumeDocument } from "@/hooks/use-resume-document";
import { useSelectedPreset } from "@/hooks/use-template-search";
import { PlatformPageScroll } from "./platform-page-scroll";
import { PlatformTemplateDrawer } from "./platform-template-drawer";
import { PlatformTemplateGallery } from "./platform-template-gallery/platform-template-gallery";
import type { GalleryPreset } from "./platform-template-gallery/platform-template-gallery-item";
import { SAMPLE_SOURCE } from "./platform-template-preview/platform-template-preview-source";
import { PlatformTemplateSplit } from "./platform-template-split";

/**
 * The template page opens on the gallery: every preset, grouped by field of
 * work, each on its field's sample person. Picking one opens its preview.
 * From `lg` the page turns into the field's presets beside the full-size
 * preview, over one bar of controls. Below `lg` the preview rises in a drawer
 * over the gallery.
 */
export function PlatformTemplateBrowser() {
  useHydrateResumeLibrary();
  const t = useTranslations("platform.templates");
  const language = useLocale() as ResumeLanguage;
  const wide = useMediaQuery(MEDIA_LG);
  const presetName = usePresetName();
  const [presetId, setPresetId] = useSelectedPreset();
  const [source, setSource] = useState(SAMPLE_SOURCE);
  const index = useProfileResumes();
  const target = pipe(
    index,
    A.find((resume) => resume.id === source),
  );
  const document = useResumeDocument(
    O.mapWithDefault(target, "", (resume) => resume.id),
    O.mapWithDefault(target, "", (resume) => resume.updatedAt),
  );
  const own = useMemo(() => {
    if (O.isNone(target) || !document) return null;
    return resumeToPreview(document);
  }, [target, document]);
  // A blank résumé would make every preset look the same, so its tiles keep the sample.
  const ownTiles = own && !isResumePreviewEmpty(own) ? own : null;
  const ownLooks = useMemo(() => {
    if (!ownTiles) return null;
    return new Map(
      A.map(TEMPLATE_PRESETS, (preset) => [
        preset.id,
        withPresetLook(ownTiles, preset),
      ]),
    );
  }, [ownTiles]);

  const items: ReadonlyArray<GalleryPreset> = A.map(
    TEMPLATE_PRESETS,
    (preset) => ({
      preset,
      name: presetName(preset),
      description: t(`descriptions.${preset.layout}`),
      preview: presetSamplePreview(preset, language),
    }),
  );
  const selected = pipe(
    items,
    A.find((item) => item.preset.id === presetId),
  );

  function itemsOf(field: TemplateField) {
    return A.filter(items, (item) => item.preset.field === field);
  }

  if (O.isSome(selected) && wide) {
    const item = selected;
    const preview = previewFor(item, target, own);
    return (
      <PlatformTemplateSplit
        item={item}
        preview={preview}
        items={A.map(itemsOf(item.preset.field), (entry) =>
          withTiles(entry, ownLooks),
        )}
        onSelect={(id) => void setPresetId(id)}
        onBack={() => void setPresetId(null)}
        source={O.isNone(target) ? SAMPLE_SOURCE : source}
        onSourceChange={setSource}
        resumes={index}
        target={O.toUndefined(target)}
        document={document}
      />
    );
  }

  return (
    <PlatformPageScroll>
      <PlatformTemplateGallery
        itemsOf={itemsOf}
        onOpen={(id) => void setPresetId(id)}
      />
      {O.isSome(selected) && (
        <PlatformTemplateDrawer
          open
          onOpenChange={(open) => {
            if (!open) void setPresetId(null);
          }}
          item={selected}
          preview={previewFor(selected, target, own)}
          source={O.isNone(target) ? SAMPLE_SOURCE : source}
          onSourceChange={setSource}
          resumes={index}
          target={O.toUndefined(target)}
          document={document}
        />
      )}
    </PlatformPageScroll>
  );
}

/** The full-size page: the sample person, or the chosen résumé once it loads. */
function previewFor(
  item: GalleryPreset,
  target: O.Option<unknown>,
  own: ResumePreview | null,
): ResumePreview | null {
  if (O.isNone(target)) return item.preview;
  if (!own) return null;
  return withPresetLook(own, item.preset);
}

function withTiles(
  item: GalleryPreset,
  looks: Map<string, ResumePreview> | null,
): GalleryPreset {
  const preview = looks?.get(item.preset.id);
  if (!preview) return item;
  return { ...item, preview };
}
