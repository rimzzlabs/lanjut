import {
  applyProfile,
  cloneResumeAsNew,
  createEmptyResume,
  type Profile,
  type Resume,
  type ResumeLanguage,
} from "@lanjut/resume";
import type { ResumeColors } from "@lanjut/resume/colors";
import { fieldSample } from "@lanjut/resume/field-samples";
import type { TemplateField } from "@lanjut/resume/template-presets";
import { nanoid } from "nanoid";

/** What a gallery preset adds to a new résumé: its look and its field's sample person. */
export interface PresetLook {
  font?: string;
  colors?: ResumeColors;
  field?: TemplateField;
}

export interface CreateResumeOptions {
  templateId?: string;
  /**
   * Where the starting content comes from: the sample fixture (default), a blank
   * document, or a parsed PDF import. When `import`, `imported` carries the
   * already-parsed document and its leftovers.
   */
  source?: "sample" | "empty" | "import";
  imported?: { resume: Resume; leftovers: string[] };
  /** Document label language; defaults to English when omitted. */
  language?: ResumeLanguage;
  /**
   * Fills the header and the summary of a sample or blank start. An import
   * keeps what the file holds.
   */
  profile?: Profile;
  look?: PresetLook;
}

/** The document a new résumé starts from: an import, a blank page, or the sample. */
function startingResume(title: string, options?: CreateResumeOptions): Resume {
  if (options?.source === "import" && options.imported) {
    // The imported document is already parsed; adopt it, retitle it, and give
    // it a fresh id so it never collides with the fixture's placeholder ids.
    return { ...options.imported.resume, id: nanoid(), title };
  }
  if (options?.source === "empty") return createEmptyResume(title);
  const sample = fieldSample(
    options?.look?.field ?? "software",
    options?.language ?? "en",
  );
  return cloneResumeAsNew(sample, title);
}

/** A sample or blank start takes its header and summary from the profile. */
function withProfile(resume: Resume, options?: CreateResumeOptions): Resume {
  if (!options?.profile || options.source === "import") return resume;
  return applyProfile(resume, options.profile);
}

function withLook(look: PresetLook | undefined): Partial<Resume> {
  if (!look) return {};
  return { font: look.font, colors: look.colors };
}

/**
 * The document `createResume` saves, built without saving it, so the create
 * flow can preview exactly what the user gets.
 */
export function buildNewResume(
  title: string,
  options?: CreateResumeOptions,
): Resume {
  const base = withProfile(startingResume(title, options), options);
  return {
    ...base,
    templateId: options?.templateId || base.templateId,
    language: options?.language || base.language,
    ...withLook(options?.look),
  };
}
