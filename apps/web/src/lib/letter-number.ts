import {
  type LetterIndexEntry,
  letterName,
} from "@lanjut/resume/letter/letter";
import { A, O, pipe } from "@mobily/ts-belt";
import { lettersOf } from "./letter-address";

/** The oldest first. An edit does not change it, so a number stays. */
function byAge(one: LetterIndexEntry, two: LetterIndexEntry): number {
  return (
    one.createdAt.localeCompare(two.createdAt) || one.id.localeCompare(two.id)
  );
}

/**
 * The number that tells a letter with no name and no company from the others
 * of its résumé. None when it is the only one.
 */
export function letterNumber(
  index: ReadonlyArray<LetterIndexEntry>,
  letter: { id: string; resumeId: string },
): O.Option<number> {
  const nameless = pipe(
    lettersOf(index, letter.resumeId),
    A.filter((item) => O.isNone(letterName(item))),
    A.sort(byAge),
  );
  if (A.length(nameless) < 2) return O.None;
  return pipe(
    A.getIndexBy(nameless, (item) => item.id === letter.id),
    O.map((place) => place + 1),
  );
}
