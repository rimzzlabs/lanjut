import { markdownToTiptap, tiptapToMarkdown } from "../interchange/markdown";
import { type CoverLetter, CURRENT_LETTER_VERSION } from "../letter/letter";
import type { ProfileBackupFile } from "./profile-backup-schema";

type BackupResume = ProfileBackupFile["profiles"][number]["resumes"][number];
type BackupLetter = BackupResume["letters"][number];

/** One letter as the file holds it, inside the résumé that it belongs to. */
export function encodeLetter(letter: CoverLetter): BackupLetter {
  return {
    id: letter.id,
    createdAt: letter.createdAt,
    updatedAt: letter.updatedAt,
    title: letter.title,
    date: letter.date,
    recipient: letter.recipient,
    subject: letter.subject,
    subjectRole: letter.subjectRole,
    greeting: letter.greeting,
    body: letter.body && tiptapToMarkdown(letter.body),
    closing: letter.closing,
    signature: letter.signature,
  };
}

/** The letter of the file. The résumé around it says whose it is. */
export function decodeLetter(
  item: BackupLetter,
  resumeId: string,
): CoverLetter {
  return {
    ...item,
    schemaVersion: CURRENT_LETTER_VERSION,
    resumeId,
    body: item.body === undefined ? undefined : markdownToTiptap(item.body),
  };
}
