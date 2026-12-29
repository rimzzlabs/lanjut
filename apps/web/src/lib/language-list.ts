import { A, pipe } from "@mobily/ts-belt";

export const LANGUAGES_SHOWN = 3;

interface SplitLanguages<T extends string> {
  shown: ReadonlyArray<T>;
  rest: ReadonlyArray<T>;
}

/** The page's language first, then the others in order, cut after the first few. */
export function splitLanguages<T extends string>(
  locales: ReadonlyArray<T>,
  current: T,
): SplitLanguages<T> {
  const ordered = pipe(
    locales,
    A.reject((locale) => locale === current),
    A.prepend(current),
  );

  return {
    shown: A.take(ordered, LANGUAGES_SHOWN),
    rest: A.drop(ordered, LANGUAGES_SHOWN),
  };
}
