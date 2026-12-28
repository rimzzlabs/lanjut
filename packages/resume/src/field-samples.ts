import { A } from "@mobily/ts-belt";
import { PERSONA_ACADEMIC_DE } from "./personas/academic-de";
import { PERSONA_ACADEMIC_EN } from "./personas/academic-en";
import { PERSONA_ACADEMIC_ES } from "./personas/academic-es";
import { PERSONA_ACADEMIC_FR } from "./personas/academic-fr";
import { PERSONA_ACADEMIC_ID } from "./personas/academic-id";
import { PERSONA_ACADEMIC_PT } from "./personas/academic-pt";
import { PERSONA_ACADEMIC_ZH } from "./personas/academic-zh";
import { PERSONA_BUSINESS_DE } from "./personas/business-de";
import { PERSONA_BUSINESS_EN } from "./personas/business-en";
import { PERSONA_BUSINESS_ES } from "./personas/business-es";
import { PERSONA_BUSINESS_FR } from "./personas/business-fr";
import { PERSONA_BUSINESS_ID } from "./personas/business-id";
import { PERSONA_BUSINESS_PT } from "./personas/business-pt";
import { PERSONA_BUSINESS_ZH } from "./personas/business-zh";
import { PERSONA_CREATIVE_DE } from "./personas/creative-de";
import { PERSONA_CREATIVE_EN } from "./personas/creative-en";
import { PERSONA_CREATIVE_ES } from "./personas/creative-es";
import { PERSONA_CREATIVE_FR } from "./personas/creative-fr";
import { PERSONA_CREATIVE_ID } from "./personas/creative-id";
import { PERSONA_CREATIVE_PT } from "./personas/creative-pt";
import { PERSONA_CREATIVE_ZH } from "./personas/creative-zh";
import { PERSONA_EDUCATION_DE } from "./personas/education-de";
import { PERSONA_EDUCATION_EN } from "./personas/education-en";
import { PERSONA_EDUCATION_ES } from "./personas/education-es";
import { PERSONA_EDUCATION_FR } from "./personas/education-fr";
import { PERSONA_EDUCATION_ID } from "./personas/education-id";
import { PERSONA_EDUCATION_PT } from "./personas/education-pt";
import { PERSONA_EDUCATION_ZH } from "./personas/education-zh";
import { PERSONA_HEALTHCARE_DE } from "./personas/healthcare-de";
import { PERSONA_HEALTHCARE_EN } from "./personas/healthcare-en";
import { PERSONA_HEALTHCARE_ES } from "./personas/healthcare-es";
import { PERSONA_HEALTHCARE_FR } from "./personas/healthcare-fr";
import { PERSONA_HEALTHCARE_ID } from "./personas/healthcare-id";
import { PERSONA_HEALTHCARE_PT } from "./personas/healthcare-pt";
import { PERSONA_HEALTHCARE_ZH } from "./personas/healthcare-zh";
import { PERSONA_MARKETING_DE } from "./personas/marketing-de";
import { PERSONA_MARKETING_EN } from "./personas/marketing-en";
import { PERSONA_MARKETING_ES } from "./personas/marketing-es";
import { PERSONA_MARKETING_FR } from "./personas/marketing-fr";
import { PERSONA_MARKETING_ID } from "./personas/marketing-id";
import { PERSONA_MARKETING_PT } from "./personas/marketing-pt";
import { PERSONA_MARKETING_ZH } from "./personas/marketing-zh";
import { PERSONA_TECHNOLOGY_DE } from "./personas/technology-de";
import { PERSONA_TECHNOLOGY_EN } from "./personas/technology-en";
import { PERSONA_TECHNOLOGY_ES } from "./personas/technology-es";
import { PERSONA_TECHNOLOGY_FR } from "./personas/technology-fr";
import { PERSONA_TECHNOLOGY_ID } from "./personas/technology-id";
import { PERSONA_TECHNOLOGY_PT } from "./personas/technology-pt";
import { PERSONA_TECHNOLOGY_ZH } from "./personas/technology-zh";
import { CANONICAL_SECTION_ORDER, getSectionSchema } from "./schema-registry";
import { SEED_RESUME } from "./seed";
import { SEED_RESUME_DE } from "./seed-de";
import { SEED_RESUME_ES } from "./seed-es";
import { SEED_RESUME_FR } from "./seed-fr";
import { SEED_RESUME_ID } from "./seed-id";
import { SEED_RESUME_PT } from "./seed-pt";
import { SEED_RESUME_ZH } from "./seed-zh";
import type { TemplateField } from "./template-presets";
import type { Resume, ResumeLanguage, Section } from "./types";

/**
 * One sample person per field of work and language. Each language has its own
 * local person, so the gallery never shows the same name twice. Software
 * engineering keeps the original samples.
 */
export const FIELD_SAMPLES: Record<
  TemplateField,
  Record<ResumeLanguage, Resume>
> = {
  software: {
    en: SEED_RESUME,
    id: SEED_RESUME_ID,
    fr: SEED_RESUME_FR,
    es: SEED_RESUME_ES,
    de: SEED_RESUME_DE,
    pt: SEED_RESUME_PT,
    zh: SEED_RESUME_ZH,
  },
  technology: {
    en: withCoreSections(PERSONA_TECHNOLOGY_EN),
    id: withCoreSections(PERSONA_TECHNOLOGY_ID),
    fr: withCoreSections(PERSONA_TECHNOLOGY_FR),
    es: withCoreSections(PERSONA_TECHNOLOGY_ES),
    de: withCoreSections(PERSONA_TECHNOLOGY_DE),
    pt: withCoreSections(PERSONA_TECHNOLOGY_PT),
    zh: withCoreSections(PERSONA_TECHNOLOGY_ZH),
  },
  creative: {
    en: withCoreSections(PERSONA_CREATIVE_EN),
    id: withCoreSections(PERSONA_CREATIVE_ID),
    fr: withCoreSections(PERSONA_CREATIVE_FR),
    es: withCoreSections(PERSONA_CREATIVE_ES),
    de: withCoreSections(PERSONA_CREATIVE_DE),
    pt: withCoreSections(PERSONA_CREATIVE_PT),
    zh: withCoreSections(PERSONA_CREATIVE_ZH),
  },
  academic: {
    en: withCoreSections(PERSONA_ACADEMIC_EN),
    id: withCoreSections(PERSONA_ACADEMIC_ID),
    fr: withCoreSections(PERSONA_ACADEMIC_FR),
    es: withCoreSections(PERSONA_ACADEMIC_ES),
    de: withCoreSections(PERSONA_ACADEMIC_DE),
    pt: withCoreSections(PERSONA_ACADEMIC_PT),
    zh: withCoreSections(PERSONA_ACADEMIC_ZH),
  },
  business: {
    en: withCoreSections(PERSONA_BUSINESS_EN),
    id: withCoreSections(PERSONA_BUSINESS_ID),
    fr: withCoreSections(PERSONA_BUSINESS_FR),
    es: withCoreSections(PERSONA_BUSINESS_ES),
    de: withCoreSections(PERSONA_BUSINESS_DE),
    pt: withCoreSections(PERSONA_BUSINESS_PT),
    zh: withCoreSections(PERSONA_BUSINESS_ZH),
  },
  healthcare: {
    en: withCoreSections(PERSONA_HEALTHCARE_EN),
    id: withCoreSections(PERSONA_HEALTHCARE_ID),
    fr: withCoreSections(PERSONA_HEALTHCARE_FR),
    es: withCoreSections(PERSONA_HEALTHCARE_ES),
    de: withCoreSections(PERSONA_HEALTHCARE_DE),
    pt: withCoreSections(PERSONA_HEALTHCARE_PT),
    zh: withCoreSections(PERSONA_HEALTHCARE_ZH),
  },
  education: {
    en: withCoreSections(PERSONA_EDUCATION_EN),
    id: withCoreSections(PERSONA_EDUCATION_ID),
    fr: withCoreSections(PERSONA_EDUCATION_FR),
    es: withCoreSections(PERSONA_EDUCATION_ES),
    de: withCoreSections(PERSONA_EDUCATION_DE),
    pt: withCoreSections(PERSONA_EDUCATION_PT),
    zh: withCoreSections(PERSONA_EDUCATION_ZH),
  },
  marketing: {
    en: withCoreSections(PERSONA_MARKETING_EN),
    id: withCoreSections(PERSONA_MARKETING_ID),
    fr: withCoreSections(PERSONA_MARKETING_FR),
    es: withCoreSections(PERSONA_MARKETING_ES),
    de: withCoreSections(PERSONA_MARKETING_DE),
    pt: withCoreSections(PERSONA_MARKETING_PT),
    zh: withCoreSections(PERSONA_MARKETING_ZH),
  },
};

/**
 * A saved résumé holds every core section, empty or not, as a blank one does.
 * A sample that leaves one out gains it here, empty and at the end, where the
 * Markdown of the code mode puts a section it does not find. Its own text
 * then reads back as the same résumé.
 */
function withCoreSections(resume: Resume): Resume {
  const missing = A.filter(
    CANONICAL_SECTION_ORDER,
    (type) =>
      type !== "custom" &&
      !A.some(resume.sections, (section) => section.type === type),
  );
  const empty = A.map(
    missing,
    (type): Section => ({
      id: `${resume.id}-${type}`,
      type,
      title: getSectionSchema(type).defaultTitle,
      entries: [],
    }),
  );
  return { ...resume, sections: A.concat(resume.sections, empty) };
}

export function fieldSample(
  field: TemplateField,
  language: ResumeLanguage,
): Resume {
  return FIELD_SAMPLES[field][language];
}
