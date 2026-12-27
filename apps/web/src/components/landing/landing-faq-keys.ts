import type { GuideSlug } from "@/lib/guides";

/**
 * The landing FAQ, in order. The list on the page and the page's FAQPage
 * structured data both read it, so they always match.
 */
export const FAQ_KEYS = [
  "ats",
  "free",
  "account",
  "files",
  "import",
  "storage",
  "whatIs",
  "noExperience",
  "length",
  "cv",
  "layout",
  "profiles",
  "language",
  "photo",
  "phone",
  "desktop",
  "ai",
  "offline",
  "openSource",
] as const;

export type FaqKey = (typeof FAQ_KEYS)[number];

/** The answers that a guide covers in full. */
export const FAQ_GUIDES: Partial<Record<FaqKey, GuideSlug>> = {
  ats: "how-to-make-an-ats-resume",
  noExperience: "ats-resume-examples",
  ai: "write-your-resume-with-ai",
};
