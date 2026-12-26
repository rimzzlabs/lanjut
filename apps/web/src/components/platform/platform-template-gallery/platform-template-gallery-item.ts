import type { TemplatePreset } from "@lanjut/resume/template-presets";
import type { ResumePreview } from "@/components/editor/resume-preview";

/** One preset as the gallery shows it: its name, its layout's description, and its page. */
export interface GalleryPreset {
  preset: TemplatePreset;
  name: string;
  description: string;
  preview: ResumePreview;
}
