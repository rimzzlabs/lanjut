import { A, G, pipe, S } from "@mobily/ts-belt";

export interface HeadingRun {
  text: string;
  punct: boolean;
}

// Plus Jakarta Sans keeps a wide left side bearing on its punctuation, so a
// tightly tracked headline shows a gap before a comma or a period. Only a mark
// right after a letter is split out, so a French space before "?" stays.
const PUNCT_AFTER_LETTER = /((?<=\p{L})[,.?!:])/u;
const PUNCT = /^[,.?!:]$/;

/** The heading text in runs, each punctuation mark that follows a letter on its own. */
export function headingRuns(text: string): ReadonlyArray<HeadingRun> {
  return pipe(
    text,
    S.splitByRe(PUNCT_AFTER_LETTER),
    A.filter(G.isString),
    A.reject(S.isEmpty),
    A.map((part) => ({ text: part, punct: PUNCT.test(part) })),
  );
}
