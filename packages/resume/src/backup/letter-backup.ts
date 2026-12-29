import { D } from "@mobily/ts-belt";
import { resumeToInterchange } from "../interchange/codec";
import { importParsedResume } from "../interchange/import-file";
import { markdownToTiptap, tiptapToMarkdown } from "../interchange/markdown";
import { validateInterchange } from "../interchange/validate";
import {
  type CoverLetter,
  CURRENT_LETTER_VERSION,
  letterLookOf,
} from "../letter/letter";
import type { ProfileBackupFile } from "./profile-backup-schema";

type BackupLetter = ProfileBackupFile["profiles"][number]["letters"][number];

/** One letter as the file holds it, with its photo under `photoKey`. */
export function encodeLetter(
  letter: CoverLetter,
  photoKey: string | undefined,
): BackupLetter {
  const document = resumeToInterchange({
    ...letterLookOf(letter),
    id: letter.id,
    schemaVersion: letter.schemaVersion,
    title: letter.title,
    header: letter.header,
    sections: [],
    createdAt: letter.createdAt,
    updatedAt: letter.updatedAt,
  });
  return {
    id: letter.id,
    createdAt: letter.createdAt,
    updatedAt: letter.updatedAt,
    resumeId: letter.resumeId,
    photo: photoKey,
    look: D.deleteKeys(document, ["photo", "sections", "sectionSpacing"]),
    date: letter.date,
    recipient: letter.recipient,
    subject: letter.subject,
    subjectRole: letter.subjectRole,
    greeting: letter.greeting,
    body: tiptapToMarkdown(letter.body),
    closing: letter.closing,
    signature: letter.signature,
    ownSignature: letter.ownSignature,
  };
}

// The look always names its own; these fill a damaged one that still passes.
const FALLBACK = { title: "", language: "en", templateId: "awal" } as const;

/** The letter of the file, or null when its look or header is damaged. */
export function decodeLetter(
  item: BackupLetter,
  photo: string | undefined,
  profileId: string,
): CoverLetter | null {
  const imported = importParsedResume(
    validateInterchange({ ...item.look, photo }),
    FALLBACK,
  );
  if (!imported.ok) return null;
  const { resume } = imported;
  return {
    ...letterLookOf(resume),
    id: item.id,
    schemaVersion: CURRENT_LETTER_VERSION,
    title: resume.title,
    profileId,
    resumeId: item.resumeId,
    header: resume.header,
    date: item.date,
    recipient: item.recipient,
    subject: item.subject,
    subjectRole: item.subjectRole,
    greeting: item.greeting,
    body: markdownToTiptap(item.body),
    closing: item.closing,
    signature: item.signature,
    ownSignature: item.ownSignature,
    createdAt: item.createdAt,
    updatedAt: item.updatedAt,
  };
}
