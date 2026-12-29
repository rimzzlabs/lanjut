import { D, O, S } from "@mobily/ts-belt";
import { nanoid } from "nanoid";
import type { Application } from "../application";
import { emptyRichTextValue } from "../factory";
import { RESUME_LABELS } from "../labels";
import { joinName } from "../person-name";
import type { Profile } from "../profile";
import { DEFAULT_TEMPLATE_ID } from "../templates";
import { joinPresent } from "../text";
import type { Field, Header, Resume, ResumeLanguage } from "../types";
import {
  type CoverLetter,
  CURRENT_LETTER_VERSION,
  LETTER_LOOK_KEYS,
  type LetterLook,
  letterLookOf,
} from "./letter";
import { LETTER_LABELS } from "./letter-labels";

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

function defaultLook(language: ResumeLanguage): LetterLook {
  return { templateId: DEFAULT_TEMPLATE_ID, language, showIcons: true };
}

export interface NewLetter {
  title: string;
  /** The day on the letter, as `YYYY-MM-DD`. */
  date: string;
  /** Gives the header when there is no résumé. The letter belongs to it. */
  profile: Profile;
  /** The language of a letter that no résumé gives one. */
  language: ResumeLanguage;
  /** The résumé whose header and look the letter copies. */
  resume?: Resume;
  /** The job it is for, which gives the company and the subject line. */
  application?: Pick<Application, "company" | "role">;
}

/**
 * A new letter. It holds only what is true: the person's own header, the
 * company and the role that the tracker knows, and the fixed words of a
 * letter. The body is empty, and its hints are never part of the document.
 */
export function createLetter(params: NewLetter): CoverLetter {
  const { resume, application } = params;
  const look = resume ? letterLookOf(resume) : defaultLook(params.language);
  const header = structuredClone(resume?.header ?? params.profile.header);
  const labels = LETTER_LABELS[look.language];
  const role = S.trim(application?.role ?? "");
  const now = new Date().toISOString();
  return {
    ...look,
    id: nanoid(),
    schemaVersion: CURRENT_LETTER_VERSION,
    title: params.title,
    profileId: params.profile.id,
    resumeId: resume?.id,
    header,
    date: params.date,
    recipient: {
      name: "",
      role: "",
      company: S.trim(application?.company ?? ""),
      address: "",
    },
    subject: S.isEmpty(role) ? "" : labels.subject(role),
    subjectRole: S.isEmpty(role) ? undefined : role,
    greeting: labels.greeting,
    body: emptyRichTextValue(),
    closing: labels.closing,
    signature: headerName(header, look.language),
    createdAt: now,
    updatedAt: now,
  };
}

/** A fixed word follows the language until the person writes their own. */
function translated(
  value: string,
  part: "greeting" | "closing",
  languages: { from: ResumeLanguage; to: ResumeLanguage },
): string {
  if (S.trim(value) !== LETTER_LABELS[languages.from][part]) return value;
  return LETTER_LABELS[languages.to][part];
}

/** The subject that Lanjut wrote, in the new language. The person's own stays. */
function translatedSubject(
  letter: CoverLetter,
  language: ResumeLanguage,
): string {
  const { subject, subjectRole } = letter;
  if (!subjectRole) return subject;
  const own = LETTER_LABELS[letter.language].subject(subjectRole);
  if (S.trim(subject) !== own) return subject;
  return LETTER_LABELS[language].subject(subjectRole);
}

/** The letter signed with the name in its header, unless the person signed it. */
export function withSignedName(letter: CoverLetter): CoverLetter {
  if (letter.ownSignature) return letter;
  return { ...letter, signature: headerName(letter.header, letter.language) };
}

/** The letter in another language: its date, and the words that Lanjut wrote. */
export function withLetterLanguage(
  letter: CoverLetter,
  language: ResumeLanguage,
): CoverLetter {
  if (letter.language === language) return letter;
  const languages = { from: letter.language, to: language };
  return withSignedName({
    ...letter,
    language,
    subject: translatedSubject(letter, language),
    greeting: translated(letter.greeting, "greeting", languages),
    closing: translated(letter.closing, "closing", languages),
  });
}

/**
 * "Match my résumé": takes the header and the look of the résumé again. The
 * words of the letter stay, except the ones that the letter gave itself.
 */
export function matchResume(letter: CoverLetter, resume: Resume): CoverLetter {
  const inLanguage = withLetterLanguage(letter, resume.language);
  return withSignedName({
    // A setting that the résumé leaves unset must go, not stay behind.
    ...D.deleteKeys(inLanguage, LETTER_LOOK_KEYS),
    ...letterLookOf(resume),
    header: structuredClone(resume.header),
    resumeId: resume.id,
  });
}

/** A copy with an id of its own. It goes to the same job, so all text stays. */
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

/** "Platform engineer, Northwind", or None when the job names neither. */
export function applicationTitle(
  application: Pick<Application, "company" | "role">,
): O.Option<string> {
  const title = joinPresent(
    [S.trim(application.role), S.trim(application.company)],
    ", ",
  );
  return S.isEmpty(title) ? O.None : O.Some(title);
}

/** "John Doe - Cover Letter - Northwind", without a file extension. */
export function letterFileName(letter: CoverLetter): string {
  return joinPresent(
    [
      headerName(letter.header, letter.language) || S.trim(letter.signature),
      LETTER_LABELS[letter.language].document,
      S.trim(letter.recipient.company),
    ],
    " - ",
  );
}
