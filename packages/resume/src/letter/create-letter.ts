import { S } from "@mobily/ts-belt";
import { nanoid } from "nanoid";
import type { Application } from "../application";
import { emptyRichTextValue } from "../factory";
import { joinPresent } from "../text";
import {
  type CoverLetter,
  CURRENT_LETTER_VERSION,
  type LetterRecipient,
} from "./letter";
import { LETTER_LABELS } from "./letter-labels";
import { headerName, type ResolvedLetter } from "./resolve-letter";

const NO_RECIPIENT: LetterRecipient = {
  name: "",
  role: "",
  company: "",
  address: "",
};

export interface NewLetter {
  resumeId: string;
  /** The day on the letter, as `YYYY-MM-DD`. */
  date: string;
  /** The job it is for, which gives the company and the subject line. */
  application?: Pick<Application, "company" | "role">;
}

/**
 * A new letter. It holds only what is true: the company and the role that the
 * tracker knows. The body is empty, and its hints are never part of the
 * document.
 */
export function createLetter(params: NewLetter): CoverLetter {
  const { application } = params;
  const role = S.trim(application?.role ?? "");
  const company = S.trim(application?.company ?? "");
  const now = new Date().toISOString();
  return {
    id: nanoid(),
    schemaVersion: CURRENT_LETTER_VERSION,
    resumeId: params.resumeId,
    title: "",
    date: params.date,
    recipient: { ...NO_RECIPIENT, company },
    subjectRole: S.isEmpty(role) ? undefined : role,
    body: emptyRichTextValue(),
    createdAt: now,
    updatedAt: now,
  };
}

/** A copy with an id of its own and all of the text. */
export function cloneLetterAsNew(
  letter: CoverLetter,
  title: string,
): CoverLetter {
  const now = new Date().toISOString();
  return {
    ...structuredClone(letter),
    id: nanoid(),
    schemaVersion: CURRENT_LETTER_VERSION,
    title,
    revision: undefined,
    createdAt: now,
    updatedAt: now,
  };
}

/**
 * A copy for another company. The body, the closing, and the signature stay.
 * Everything that can name the old job goes: the name of the letter, the
 * recipient, the subject, and the greeting, which goes back to the fixed one.
 */
export function duplicateForCompany(
  letter: CoverLetter,
  date: string,
): CoverLetter {
  return {
    ...cloneLetterAsNew(letter, ""),
    date,
    recipient: NO_RECIPIENT,
    subject: undefined,
    subjectRole: undefined,
    greeting: undefined,
  };
}

/** "John Doe - Cover Letter - Northwind", without a file extension. */
export function letterFileName(letter: ResolvedLetter): string {
  return joinPresent(
    [
      headerName(letter.header, letter.language) || S.trim(letter.signature),
      LETTER_LABELS[letter.language].document,
      S.trim(letter.recipient.company),
    ],
    " - ",
  );
}
