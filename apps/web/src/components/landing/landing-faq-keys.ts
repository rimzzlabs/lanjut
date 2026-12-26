/**
 * The landing FAQ, in order. The accordion and the page's FAQPage
 * structured data both read this list, so they always match.
 */
export const FAQ_KEYS = [
  "whatIs",
  "free",
  "account",
  "ats",
  "noExperience",
  "length",
  "files",
  "cv",
  "layout",
  "import",
  "profiles",
  "language",
  "photo",
  "phone",
  "desktop",
  "ai",
  "storage",
  "offline",
  "openSource",
] as const;

export type FaqKey = (typeof FAQ_KEYS)[number];
