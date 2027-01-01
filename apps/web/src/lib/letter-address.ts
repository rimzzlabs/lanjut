import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { A, O, pipe } from "@mobily/ts-belt";
import { neighborTab } from "./resume-tabs";
import { editorHref, letterHref } from "./routes";

type Letters = ReadonlyArray<LetterIndexEntry>;

/** The letters of one résumé, in the order of the index: newest first. */
export function lettersOf(index: Letters, resumeId: string): Letters {
  return A.filter(index, (letter) => letter.resumeId === resumeId);
}

/** The letter that takes over when this one goes: the one after it, else before. */
export function letterAfter(
  index: Letters,
  letter: { id: string; resumeId: string },
): O.Option<LetterIndexEntry> {
  const letters = lettersOf(index, letter.resumeId);
  return pipe(
    neighborTab(
      A.map(letters, (item) => item.id),
      letter.id,
    ),
    O.flatMap((id) => A.find(letters, (item) => item.id === id)),
  );
}

/** The address of a letter, or of the résumé when there is none. */
export function letterOrResumeHref(
  letter: O.Option<LetterIndexEntry>,
  resumeId: string,
): string {
  return O.mapWithDefault<LetterIndexEntry, string>(
    letter,
    editorHref(resumeId),
    letterHref,
  );
}

/** Where `/workspace/<id>/letter` leads: the most recent letter, or the résumé. */
export function lettersLanding(index: Letters, resumeId: string): string {
  return letterOrResumeHref(A.head(lettersOf(index, resumeId)), resumeId);
}
