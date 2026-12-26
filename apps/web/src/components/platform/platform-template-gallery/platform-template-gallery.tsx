import {
  TEMPLATE_FIELDS,
  type TemplateField,
} from "@lanjut/resume/template-presets";
import { useTranslations } from "use-intl";
import type { GalleryPreset } from "./platform-template-gallery-item";
import { PlatformTemplateGallerySection } from "./platform-template-gallery-section";

/**
 * Every preset, grouped by field of work from top to bottom. Each field shows
 * its own sample person, so a nurse sees a nurse's résumé.
 */
export function PlatformTemplateGallery(props: {
  itemsOf: (field: TemplateField) => ReadonlyArray<GalleryPreset>;
  onOpen: (presetId: string) => void;
}) {
  const t = useTranslations("platform.templates");

  return (
    <div className="mx-auto flex w-full max-w-7xl flex-col gap-14">
      <h1 className="sr-only">{t("heading")}</h1>
      {TEMPLATE_FIELDS.map((field, index) => (
        <PlatformTemplateGallerySection
          key={field}
          first={index === 0}
          field={field}
          items={props.itemsOf(field)}
          onOpen={props.onOpen}
        />
      ))}
    </div>
  );
}
