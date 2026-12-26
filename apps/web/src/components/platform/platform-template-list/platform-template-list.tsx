import { RadioGroup } from "@lanjut/ui/components/radio-group";
import { useTranslations } from "use-intl";
import type { GalleryPreset } from "../platform-template-gallery/platform-template-gallery-item";
import { PlatformTemplateTileRadio } from "../platform-template-tile/platform-template-tile-radio";

interface PlatformTemplateListProps {
  items: ReadonlyArray<GalleryPreset>;
  value: string;
  onValueChange: (presetId: string) => void;
}

/**
 * From `lg`: the presets of one field as one choice, small pages in two
 * columns beside the preview. The arrow keys move the choice, and the
 * preview follows it.
 */
export function PlatformTemplateList(props: PlatformTemplateListProps) {
  const t = useTranslations("platform.templates");

  return (
    <RadioGroup
      aria-label={t("listLabel")}
      value={props.value}
      onValueChange={(value) => props.onValueChange(value as string)}
      className="grid grid-cols-2 gap-x-5 gap-y-6"
    >
      {props.items.map((item) => (
        <PlatformTemplateTileRadio
          key={item.preset.id}
          value={item.preset.id}
          layout={item.preset.layout}
          name={item.name}
          description={item.description}
          preview={item.preview}
        />
      ))}
    </RadioGroup>
  );
}
