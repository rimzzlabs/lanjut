import {
  presetColors,
  type TemplatePreset,
} from "@lanjut/resume/template-presets";
import type { PresetLook } from "@/lib/store/new-resume";

/** What using a preset gives a résumé: its colors, its font, and its field's sample person. */
export function presetLook(preset: TemplatePreset): PresetLook {
  return {
    font: preset.font,
    colors: presetColors(preset),
    field: preset.field,
  };
}
