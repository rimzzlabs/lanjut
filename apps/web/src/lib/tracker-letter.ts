import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { A } from "@mobily/ts-belt";

interface LetterChoice {
  /** The letter that the job records now. */
  letterId: string;
  /** The résumé that the job goes to. */
  resumeId: string;
  letters: ReadonlyArray<LetterIndexEntry>;
}

/**
 * Whether the letter of a job can stay when its résumé changes. A letter
 * belongs to one résumé, so one of another résumé was not sent with it.
 */
export function letterStays(choice: LetterChoice): boolean {
  return A.some(
    choice.letters,
    (letter) =>
      letter.id === choice.letterId && letter.resumeId === choice.resumeId,
  );
}
