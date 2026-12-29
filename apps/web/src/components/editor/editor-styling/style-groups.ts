import type { Resume } from "@lanjut/resume";
import { isLetter, type PageDocument } from "@/lib/page-document";
import type { DocumentChange } from "@/lib/store/open-document";
import { withoutKeys } from "./styling-values";

export type StyleGroupId =
  | "typography"
  | "spacing"
  | "colors"
  | "contactLabels";

interface StyleGroup {
  /** Whether every setting in the group still has its default. */
  isDefault: (document: PageDocument) => boolean;
  reset: DocumentChange;
}

/** The settings of a résumé that a letter has no use for. */
function sectionLook(
  document: PageDocument,
): Pick<Resume, "titleScale" | "sectionSpacing"> {
  return isLetter(document) ? {} : document;
}

function resetSpacing<T extends PageDocument>(document: T): T {
  const base = { ...withoutKeys(document, ["lineHeight"]), letterSpacing: 0 };
  return isLetter(document) ? base : { ...base, sectionSpacing: 0 };
}

// A deleted setting falls back to the template's own value.
export const STYLE_GROUPS: Record<StyleGroupId, StyleGroup> = {
  typography: {
    isDefault: (document) =>
      !document.font &&
      (document.nameScale ?? 1) === 1 &&
      (sectionLook(document).titleScale ?? 1) === 1 &&
      (document.bodyScale ?? 1) === 1,
    reset: (document) =>
      withoutKeys(document, ["font", "nameScale", "titleScale", "bodyScale"]),
  },
  spacing: {
    isDefault: (document) =>
      (sectionLook(document).sectionSpacing ?? 0) === 0 &&
      document.lineHeight == null &&
      (document.letterSpacing ?? 0) === 0,
    reset: resetSpacing,
  },
  colors: {
    isDefault: (document) => document.colors === undefined,
    reset: (document) => withoutKeys(document, ["colors"]),
  },
  contactLabels: {
    isDefault: (document) => document.contactLabels === undefined,
    reset: (document) => withoutKeys(document, ["contactLabels"]),
  },
};
