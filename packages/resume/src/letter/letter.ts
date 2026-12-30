import { A, type O, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import type { Resume } from "../types";

/**
 * The field-shape version of a cover letter. It is the letter's own: a letter
 * and a résumé are two stored documents, and each has its own ladder.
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
 * A cover letter: the content only. It belongs to one résumé, and it prints
 * with the header and the look of that résumé (`resolveLetter`), so an edit of
 * the résumé shows in every letter of it.
 *
 * `subject`, `greeting`, `body`, `closing`, and `signature` are the person's own
 * words. While one is unset, Lanjut writes it in the language of the résumé. An
 * empty text is the person's own choice too, and it stays empty.
 */
export interface CoverLetter {
  id: string;
  schemaVersion: number;
  resumeId: string;
  /** What the person calls it, or empty. It never prints; see `letterName`. */
  title: string;
  /** The day on the letter as `YYYY-MM-DD`, or empty. It never moves by itself. */
  date: string;
  recipient: LetterRecipient;
  subject?: string;
  /** The role in the subject line that Lanjut writes. */
  subjectRole?: string;
  greeting?: string;
  /**
   * Restricted rich text, like every text of a résumé. While it is unset, the
   * letter has the template of Lanjut (`templateBody`). The first edit sets it.
   */
  body?: JSONContent;
  closing?: string;
  signature?: string;
  /** How many times the stored copy was written; see `Resume.revision`. */
  revision?: number;
  /** ISO 8601. */
  createdAt: string;
  /** ISO 8601. */
  updatedAt: string;
}

/** What a list shows of a letter. */
export interface LetterIndexEntry {
  id: string;
  resumeId: string;
  title: string;
  company: string;
  createdAt: string;
  updatedAt: string;
}

export function letterIndexEntry(letter: CoverLetter): LetterIndexEntry {
  return {
    id: letter.id,
    resumeId: letter.resumeId,
    title: letter.title,
    company: letter.recipient.company,
    createdAt: letter.createdAt,
    updatedAt: letter.updatedAt,
  };
}

/** The name that the person gave it, else its company. None when it has neither. */
export function letterName(
  letter: Pick<LetterIndexEntry, "title" | "company">,
): O.Option<string> {
  return pipe(
    [letter.title, letter.company],
    A.map(S.trim),
    A.find(S.isNotEmpty),
  );
}
