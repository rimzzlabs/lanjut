import { useTranslations } from "use-intl";
import { PlatformTemplateTileLabel } from "../platform-template-tile/platform-template-tile-label";
import { PlatformTemplateTilePaper } from "../platform-template-tile/platform-template-tile-paper";
import type { GalleryPreset } from "./platform-template-gallery-item";

/** A preset's first page and name. A press opens the preset's preview. */
export function PlatformTemplateGalleryCard(props: {
  id: string | undefined;
  item: GalleryPreset;
  onOpen: () => void;
}) {
  const t = useTranslations("platform.templates");

  return (
    <button
      id={props.id}
      type="button"
      aria-label={t("previewLabel", { name: props.item.name })}
      onClick={props.onOpen}
      className="group/tile flex h-full w-full cursor-pointer flex-col gap-2.5 rounded-md text-left outline-none"
    >
      <PlatformTemplateTilePaper
        template={props.item.preset.layout}
        preview={props.item.preview}
      />
      <PlatformTemplateTileLabel
        name={props.item.name}
        description={props.item.description}
      />
    </button>
  );
}
