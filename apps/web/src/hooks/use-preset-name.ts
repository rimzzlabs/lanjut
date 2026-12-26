import type { TemplatePreset } from "@lanjut/resume/template-presets";
import { templateNameOf } from "@lanjut/resume/templates";
import { A, pipe } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { FONT_LABELS, type FontId } from "@/lib/fonts";

/**
 * A preset's name: the layout, then its color and font when it has them, such
 * as "Kode · Teal". The layout name stays first, so presets of one layout
 * read as a family.
 */
export function usePresetName() {
  const t = useTranslations("editor.styling.swatches");

  return function presetName(preset: TemplatePreset): string {
    return pipe(
      [
        templateNameOf(preset.layout),
        preset.swatch ? t(preset.swatch) : undefined,
        preset.font ? FONT_LABELS[preset.font as FontId] : undefined,
      ],
      A.filter((part): part is string => part !== undefined),
      A.join(" · "),
    );
  };
}
