import { withLetterLanguage } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import type { Resume, ResumeLanguage, Section } from "@lanjut/resume/types";

/** A document that the person edits on its own pages. */
export type PageDocument = Resume | CoverLetter;

export function isLetter(document: PageDocument): document is CoverLetter {
  return !("sections" in document);
}

/** The sections of a résumé. A letter has none. */
export function sectionsOf(document: PageDocument): ReadonlyArray<Section> {
  return isLetter(document) ? [] : document.sections;
}

/** The document in another language. A letter also translates its fixed words. */
export function withDocumentLanguage<T extends PageDocument>(
  document: T,
  language: ResumeLanguage,
): T {
  if (isLetter(document)) return withLetterLanguage(document, language) as T;
  return { ...document, language };
}
