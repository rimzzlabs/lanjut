import { TEMPLATE_PRESETS } from "@lanjut/resume/template-presets";
import { A } from "@mobily/ts-belt";
import { parseAsStringLiteral, useQueryState } from "nuqs";

const PRESET_IDS = A.map(TEMPLATE_PRESETS, (preset) => preset.id);

/**
 * The preset open in the preview, held in the `template` URL param. With no
 * param the page shows the whole gallery.
 */
export function useSelectedPreset() {
  return useQueryState("template", parseAsStringLiteral(PRESET_IDS));
}
