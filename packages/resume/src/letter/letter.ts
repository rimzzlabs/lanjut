import { D } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import type { Header, Resume, ResumeIndexEntry } from "../types";

/**
 * The field-shape version of a cover letter. It is the letter's own: a letter
 * and a résumé are two documents, and each has its own ladder. A change to
 * the shape of `Header` needs a step in both.
 */
export const CURRENT_LETTER_VERSION = 1;

/** The settings of a résumé that also draw a letter. */
export const LETTER_LOOK_KEYS = [
  "templateId",
  "language",
  "showIcons",
  "photoSize",
  "photoRadius",
  "photoAlign",
  "font",
  "letterSpacing",
  "lineHeight",
  "nameScale",
  "bodyScale",
  "colors",
  "contactLabels",
] as const satisfies ReadonlyArray<keyof Resume>;

export type LetterLook = Pick<Resume, (typeof LETTER_LOOK_KEYS)[number]>;

/** Who the letter goes to. Every part is optional and empty when unset. */
export interface LetterRecipient {
  name: string;
  role: string;
  company: string;
  /** A street address, or only a city, on one line. */
  address: string;
}

export type RecipientField = keyof LetterRecipient;

/** The recipient's lines in the order that they print. */
export const RECIPIENT_FIELDS: ReadonlyArray<RecipientField> = [
  "name",
  "role",
  "company",
  "address",
];

/**
 * A cover letter: a document of its own, in its own IndexedDB store. Its
 * header and look are copies of the résumé it was made from, so an edit or a
 * delete of that résumé never changes a letter that already went out.
 */
export interface CoverLetter extends LetterLook {
  id: string;
  schemaVersion: number;
  /** What the person calls it in the library. It never prints. */
  title: string;
  /** The profile it belongs to; same rule as `Resume.profileId`. */
  profileId?: string;
  /** The résumé it was made from. That résumé can be gone. */
  resumeId?: string;
  header: Header;
  /** The day on the letter as `YYYY-MM-DD`, or empty. It never moves by itself. */
  date: string;
  recipient: LetterRecipient;
  /** The subject line, or empty. */
  subject: string;
  /** The role that Lanjut wrote into the subject, to write that line again in another language. */
  subjectRole?: string;
  greeting: string;
  /** Restricted rich text, like every text of a résumé. */
  body: JSONContent;
  closing: string;
  signature: string;
  /** The person wrote or emptied the signature, so it no longer follows the name. */
  ownSignature?: boolean;
  /** How many times the stored copy was written; see `Resume.revision`. */
  revision?: number;
  /** ISO 8601. */
  createdAt: string;
  /** ISO 8601. */
  updatedAt: string;
}

/** What the library shows of a letter. */
export interface LetterIndexEntry extends ResumeIndexEntry {
  company: string;
}

export function letterIndexEntry(letter: CoverLetter): LetterIndexEntry {
  return {
    id: letter.id,
    title: letter.title,
    updatedAt: letter.updatedAt,
    profileId: letter.profileId,
    company: letter.recipient.company,
  };
}

/** The look of a résumé or a letter, with the settings that it leaves unset. */
export function letterLookOf(source: LetterLook): LetterLook {
  return structuredClone(D.selectKeys(source, LETTER_LOOK_KEYS));
}
