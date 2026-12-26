import { A, O, pipe } from "@mobily/ts-belt";
import { COLOR_SWATCHES, type ResumeColors, type SwatchId } from "./colors";
import type { TemplateId } from "./templates";

/**
 * The fields of work that group the template gallery, top to bottom. Each
 * field has its own sample person (`field-samples.ts`), so a preset shows the
 * résumé of someone who would pick it.
 */
export type TemplateField =
  | "software"
  | "technology"
  | "creative"
  | "academic"
  | "business"
  | "healthcare"
  | "education"
  | "marketing";

export const TEMPLATE_FIELDS: ReadonlyArray<TemplateField> = [
  "software",
  "technology",
  "creative",
  "academic",
  "business",
  "healthcare",
  "education",
  "marketing",
];

/**
 * A look in the gallery: one layout, with an optional color and font. A preset
 * is presentation only. Using it sets the résumé's `templateId`, `colors`, and
 * `font`, and the structure stays the layout's own. A layout's plain preset
 * keeps the layout's id, so an address such as `?template=kode` still works.
 */
export interface TemplatePreset {
  id: string;
  layout: TemplateId;
  field: TemplateField;
  swatch?: SwatchId;
  /** A font catalog id (`apps/web/src/lib/fonts.ts`). */
  font?: string;
}

type PresetSpec = readonly [TemplateId, SwatchId?, string?];

const FIELD_PRESETS: Record<TemplateField, ReadonlyArray<PresetSpec>> = {
  software: [
    ["kode"],
    ["ketik"],
    ["mesin"],
    ["kode", "teal"],
    ["kode", "blue"],
    ["ketik", "green"],
    ["garis", "blue"],
    ["awal", "teal"],
    ["lugas", "slate"],
    ["segar", "blue"],
    ["ringkas", "teal"],
    ["elok", "green"],
    ["tegas", "slate"],
  ],
  technology: [
    ["lugas"],
    ["garis"],
    ["segar"],
    ["lugas", "navy"],
    ["garis", "purple"],
    ["rapi", "blue"],
    ["segar", "teal"],
    ["ringkas", "navy"],
    ["tegas", "blue"],
    ["elok", "purple"],
    ["ketat", "navy"],
    ["tengah", "teal"],
    ["tebal", "blue"],
  ],
  creative: [
    ["luasa"],
    ["tebal"],
    ["elok"],
    ["luasa", "rust"],
    ["tebal", "purple"],
    ["jurnal", "red"],
    ["elok", "rust"],
    ["anggun", "purple"],
    ["tengah", "red"],
    ["segar", "purple"],
    ["mesin", "rust"],
    ["garis", "red"],
    ["tegas", "purple"],
  ],
  academic: [
    ["kertas"],
    ["jurnal"],
    ["anggun"],
    ["kertas", "navy"],
    ["klasik", "navy"],
    ["anggun", "green"],
    ["jurnal", "slate"],
    ["ketat", "rust"],
    ["polos", "navy"],
    ["tengah", "slate"],
    ["mesin", "slate"],
    ["klasik", "green", "eb-garamond"],
  ],
  business: [
    ["rapi"],
    ["ketat"],
    ["klasik"],
    ["ringkas"],
    ["rapi", "navy"],
    ["polos", "slate"],
    ["ketat", "slate"],
    ["klasik", "blue"],
    ["tegas", "navy"],
    ["ringkas", "slate"],
    ["lugas", "blue"],
    ["garis", "green"],
  ],
  healthcare: [
    ["polos"],
    ["polos", "teal"],
    ["rapi", "teal"],
    ["awal", "green"],
    ["garis", "teal"],
    ["lugas", "green"],
    ["tengah", "blue"],
    ["segar", "green"],
    ["klasik", "teal"],
    ["ringkas", "blue"],
    ["elok", "teal"],
    ["kertas", "green"],
  ],
  education: [
    ["tengah"],
    ["awal"],
    ["tengah", "green"],
    ["awal", "rust"],
    ["klasik", "purple"],
    ["anggun", "rust"],
    ["rapi", "green"],
    ["elok", "blue"],
    ["polos", "blue"],
    ["luasa", "green"],
    ["jurnal", "purple"],
    ["kertas", "rust"],
  ],
  marketing: [
    ["tegas"],
    ["tebal", "red"],
    ["segar", "red"],
    ["lugas", "red"],
    ["elok", "red"],
    ["luasa", "purple"],
    ["garis", "rust"],
    ["jurnal", "rust"],
    ["tegas", "red"],
    ["tengah", "purple"],
    ["awal", "blue"],
    ["rapi", "purple"],
    ["ketik", "purple"],
  ],
};

const FONT_ID_SUFFIX: Record<string, string> = {
  "eb-garamond": "garamond",
};

function presetId(spec: PresetSpec): string {
  const [layout, swatch, font] = spec;
  return pipe(
    [layout, swatch, font ? (FONT_ID_SUFFIX[font] ?? font) : undefined],
    A.filter((part): part is string => part !== undefined),
    A.join("-"),
  );
}

function toPreset(field: TemplateField, spec: PresetSpec): TemplatePreset {
  const [layout, swatch, font] = spec;
  return { id: presetId(spec), layout, field, swatch, font };
}

/** Every preset, field by field, in gallery order. */
export const TEMPLATE_PRESETS: ReadonlyArray<TemplatePreset> = pipe(
  TEMPLATE_FIELDS,
  A.map((field) =>
    A.map(FIELD_PRESETS[field], (spec) => toPreset(field, spec)),
  ),
  A.flat,
);

export function presetsOfField(
  field: TemplateField,
): ReadonlyArray<TemplatePreset> {
  return A.filter(TEMPLATE_PRESETS, (preset) => preset.field === field);
}

export function findPreset(id: string): O.Option<TemplatePreset> {
  return A.find(TEMPLATE_PRESETS, (preset) => preset.id === id);
}

/**
 * The colors a preset gives the résumé: its swatch on the name, the headings,
 * the rules, and the links. Every swatch passes AA as text on the paper, so
 * each part may take it. No swatch keeps the layout's own colors.
 */
export function presetColors(preset: TemplatePreset): ResumeColors | undefined {
  const swatch = preset.swatch;
  if (swatch === undefined) return undefined;
  return pipe(
    COLOR_SWATCHES,
    A.find((entry) => entry.id === swatch),
    O.mapWithDefault<{ id: SwatchId; hex: string }, ResumeColors | undefined>(
      undefined,
      (entry) => ({
        name: entry.hex,
        heading: entry.hex,
        rule: entry.hex,
        link: entry.hex,
      }),
    ),
  );
}
