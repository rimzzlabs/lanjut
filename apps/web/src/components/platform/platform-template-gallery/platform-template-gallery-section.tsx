import type { TemplateField } from "@lanjut/resume/template-presets";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { PlatformTemplateGalleryCard } from "./platform-template-gallery-card";
import type { GalleryPreset } from "./platform-template-gallery-item";

/** One field of work: its name, who the pages show, and its presets in a grid. */
export function PlatformTemplateGallerySection(props: {
  /** The first section carries the tour's anchors. */
  first: boolean;
  field: TemplateField;
  items: ReadonlyArray<GalleryPreset>;
  onOpen: (presetId: string) => void;
}) {
  const t = useTranslations("platform.templates.fields");
  const headingId = useId();

  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-5">
      <div
        id={props.first ? "tour-template-list" : undefined}
        className="flex flex-col gap-1"
      >
        <h2
          id={headingId}
          className="font-brand text-xl font-extrabold tracking-[-0.03em]"
        >
          {t(`${props.field}.title`)}
        </h2>
        <p className="max-w-prose text-sm text-muted-foreground">
          {t(`${props.field}.body`)}
        </p>
      </div>
      <ul className="grid grid-cols-2 gap-x-4 gap-y-7 sm:grid-cols-3 sm:gap-x-5 xl:grid-cols-4 xl:gap-x-6">
        {props.items.map((item, index) => (
          <li key={item.preset.id}>
            <PlatformTemplateGalleryCard
              id={props.first && index === 0 ? "tour-template-try" : undefined}
              item={item}
              onOpen={() => props.onOpen(item.preset.id)}
            />
          </li>
        ))}
      </ul>
    </section>
  );
}
