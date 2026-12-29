import { updateSectionById, updateSections } from "@lanjut/resume";
import type { Entry, Resume } from "@lanjut/resume/types";
import { A, F, O, pipe } from "@mobily/ts-belt";
import { plain, plainValue, sectionOfType } from "./resume-form-adapter-shared";

export interface SkillItemValues {
  entryId: string;
  name: string;
  level: string;
}

export interface SkillsFormValues {
  skills: SkillItemValues[];
}

export interface CertificationItemValues {
  entryId: string;
  name: string;
  issuer: string;
  url: string;
}

export interface CertificationsFormValues {
  certifications: CertificationItemValues[];
}

export interface LanguageItemValues {
  entryId: string;
  name: string;
  level: string;
}

export interface LanguagesFormValues {
  languages: LanguageItemValues[];
}

// --- Skills (repeating section, one plain name per skill) -------------------

export function skillsEntries(resume: Resume): ReadonlyArray<Entry> {
  return pipe(
    sectionOfType(resume, "skills"),
    O.mapWithDefault([], (section) => section.entries),
  );
}

export function toSkillsValues(resume: Resume): SkillsFormValues {
  return {
    skills: pipe(
      skillsEntries(resume),
      A.map((entry) => ({
        entryId: entry.id,
        name: plainValue(entry.fields.name),
        level: plainValue(entry.fields.level),
      })),
      F.toMutable,
    ),
  };
}

export function applySkillsValues(
  resume: Resume,
  values: SkillsFormValues,
): Resume {
  const section = sectionOfType(resume, "skills");
  if (O.isNone(section)) return resume;
  const entries = pipe(
    values.skills,
    A.map((item) => ({
      id: item.entryId,
      fields: { name: plain(item.name), level: plain(item.level) },
    })),
  );
  return updateSections(
    resume,
    updateSectionById(section.id, (current) => ({ ...current, entries })),
  );
}

// --- Certifications (repeating: name, issuer, url) --------------------------

export function certificationEntries(resume: Resume): ReadonlyArray<Entry> {
  return pipe(
    sectionOfType(resume, "certifications"),
    O.mapWithDefault([], (section) => section.entries),
  );
}

export function toCertificationsValues(
  resume: Resume,
): CertificationsFormValues {
  return {
    certifications: pipe(
      certificationEntries(resume),
      A.map((entry) => ({
        entryId: entry.id,
        name: plainValue(entry.fields.name),
        issuer: plainValue(entry.fields.issuer),
        url: plainValue(entry.fields.url),
      })),
      F.toMutable,
    ),
  };
}

export function applyCertificationsValues(
  resume: Resume,
  values: CertificationsFormValues,
): Resume {
  const section = sectionOfType(resume, "certifications");
  if (O.isNone(section)) return resume;
  const entries = pipe(
    values.certifications,
    A.map((item) => ({
      id: item.entryId,
      fields: {
        name: plain(item.name),
        issuer: plain(item.issuer),
        url: plain(item.url),
      },
    })),
  );
  return updateSections(
    resume,
    updateSectionById(section.id, (current) => ({ ...current, entries })),
  );
}

// --- Languages (repeating: name + proficiency level) -----------------------

export function languageEntries(resume: Resume): ReadonlyArray<Entry> {
  return pipe(
    sectionOfType(resume, "languages"),
    O.mapWithDefault([], (section) => section.entries),
  );
}

export function toLanguagesValues(resume: Resume): LanguagesFormValues {
  return {
    languages: pipe(
      languageEntries(resume),
      A.map((entry) => ({
        entryId: entry.id,
        name: plainValue(entry.fields.name),
        level: plainValue(entry.fields.level),
      })),
      F.toMutable,
    ),
  };
}

export function applyLanguagesValues(
  resume: Resume,
  values: LanguagesFormValues,
): Resume {
  const section = sectionOfType(resume, "languages");
  if (O.isNone(section)) return resume;
  const entries = pipe(
    values.languages,
    A.map((item) => ({
      id: item.entryId,
      fields: { name: plain(item.name), level: plain(item.level) },
    })),
  );
  return updateSections(
    resume,
    updateSectionById(section.id, (current) => ({ ...current, entries })),
  );
}
