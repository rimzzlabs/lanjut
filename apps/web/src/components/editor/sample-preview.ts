import { type ResumeLanguage, SAMPLE_RESUMES } from "@lanjut/resume";
import { fieldSample } from "@lanjut/resume/field-samples";
import {
  presetColors,
  type TemplateField,
  type TemplatePreset,
} from "@lanjut/resume/template-presets";
import type { ResumePreview } from "./resume-preview";
import { resumeToPreview } from "./resume-to-preview";

const SAMPLE_PREVIEWS: Record<ResumeLanguage, ResumePreview> = {
  en: resumeToPreview(SAMPLE_RESUMES.en),
  id: resumeToPreview(SAMPLE_RESUMES.id),
  fr: resumeToPreview(SAMPLE_RESUMES.fr),
  es: resumeToPreview(SAMPLE_RESUMES.es),
  de: resumeToPreview(SAMPLE_RESUMES.de),
  pt: resumeToPreview(SAMPLE_RESUMES.pt),
  zh: resumeToPreview(SAMPLE_RESUMES.zh),
};

/** The sample résumé's preview in a document language. */
export function samplePreview(language: ResumeLanguage): ResumePreview {
  return SAMPLE_PREVIEWS[language];
}

const fieldPreviews = new Map<string, ResumePreview>();

/** The preview of a field's sample person, built once per field and language. */
export function fieldSamplePreview(
  field: TemplateField,
  language: ResumeLanguage,
): ResumePreview {
  const key = `${field}:${language}`;
  const cached = fieldPreviews.get(key);
  if (cached) return cached;
  const preview = resumeToPreview(fieldSample(field, language));
  fieldPreviews.set(key, preview);
  return preview;
}

/** A preview in a preset's look: its font and its colors, or the layout's own. */
export function withPresetLook(
  preview: ResumePreview,
  preset: TemplatePreset,
): ResumePreview {
  return {
    ...preview,
    font: preset.font ?? null,
    colors: presetColors(preset) ?? {},
  };
}

const presetPreviews = new Map<string, ResumePreview>();

/** A preset on its field's sample person, built once per preset and language. */
export function presetSamplePreview(
  preset: TemplatePreset,
  language: ResumeLanguage,
): ResumePreview {
  const key = `${preset.id}:${language}`;
  const cached = presetPreviews.get(key);
  if (cached) return cached;
  const preview = withPresetLook(
    fieldSamplePreview(preset.field, language),
    preset,
  );
  presetPreviews.set(key, preview);
  return preview;
}
