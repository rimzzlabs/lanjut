import { D, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { RESUME_LABELS } from "../labels";
import { joinName } from "../person-name";
import type { Field, Header, Resume, ResumeLanguage } from "../types";
import { type CoverLetter, LETTER_LOOK_KEYS, type LetterLook } from "./letter";
import { LETTER_LABELS } from "./letter-labels";
import { templateBody } from "./template-body";

const WORD_KEYS = ["subject", "greeting", "closing", "signature"] as const;

type LetterWords = Record<(typeof WORD_KEYS)[number], string>;

/** A letter as it prints: its content on the header and the look of its résumé. */
export interface ResolvedLetter
  extends Omit<CoverLetter, keyof LetterWords | "body">,
    LetterWords,
    LetterLook {
  header: Header;
  body: JSONContent;
  /** The same object as `body` while the person has not edited the template. */
  template?: JSONContent;
}

function plain(field: Field | undefined): string {
  return field?.kind === "plain" ? S.trim(field.value) : "";
}

/** The name as the header prints it, which is also how the person signs. */
export function headerName(header: Header, language: ResumeLanguage): string {
  const { firstName, lastName } = header.fields;
  return joinName(
    { firstName: plain(firstName), lastName: plain(lastName) },
    RESUME_LABELS[language].familyNameFirst === true,
  );
}

type WordSource = Pick<ResolvedLetter, "header" | "language" | "subjectRole">;

/** What Lanjut writes where the person wrote nothing of their own. */
function fixedWords(source: WordSource): LetterWords {
  const labels = LETTER_LABELS[source.language];
  const { subjectRole } = source;
  return {
    subject: subjectRole ? labels.subject(subjectRole) : "",
    greeting: labels.greeting,
    closing: labels.closing,
    signature: headerName(source.header, source.language),
  };
}

export function resolveLetter(
  letter: CoverLetter,
  resume: Resume,
): ResolvedLetter {
  const { header, language } = resume;
  const fixed = fixedWords({
    header,
    language,
    subjectRole: letter.subjectRole,
  });
  const body = letter.body ?? templateBody(letter, resume);
  return {
    ...D.selectKeys(resume, LETTER_LOOK_KEYS),
    ...letter,
    header,
    body,
    template: letter.body ? undefined : body,
    subject: letter.subject ?? fixed.subject,
    greeting: letter.greeting ?? fixed.greeting,
    closing: letter.closing ?? fixed.closing,
    signature: letter.signature ?? fixed.signature,
  };
}

/**
 * The part of a resolved letter that is stored. A word that equals what Lanjut
 * writes there is Lanjut's again, so it follows the résumé. The body is the
 * person's from the first edit on, whatever it says.
 */
export function letterContent(resolved: ResolvedLetter): CoverLetter {
  const fixed = fixedWords(resolved);
  const own = (key: keyof LetterWords) =>
    resolved[key] === fixed[key] ? undefined : resolved[key];
  return {
    id: resolved.id,
    schemaVersion: resolved.schemaVersion,
    resumeId: resolved.resumeId,
    title: resolved.title,
    date: resolved.date,
    recipient: resolved.recipient,
    subject: own("subject"),
    subjectRole: resolved.subjectRole,
    greeting: own("greeting"),
    body: resolved.body === resolved.template ? undefined : resolved.body,
    closing: own("closing"),
    signature: own("signature"),
    revision: resolved.revision,
    createdAt: resolved.createdAt,
    updatedAt: resolved.updatedAt,
  };
}
