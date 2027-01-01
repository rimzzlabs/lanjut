import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import type { Resume, Section } from "@lanjut/resume/types";

/** A document that the person edits on its own pages. */
export type PageDocument = Resume | ResolvedLetter;

export function isLetter(document: PageDocument): document is ResolvedLetter {
  return !("sections" in document);
}

/** The sections of a résumé. A letter has none. */
export function sectionsOf(document: PageDocument): ReadonlyArray<Section> {
  return isLetter(document) ? [] : document.sections;
}
