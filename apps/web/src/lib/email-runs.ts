import { A, G, pipe, S } from "@mobily/ts-belt";

export interface EmailRun {
  text: string;
  email: boolean;
}

const EMAIL_WORD = /(\be-mail[\p{L}-]*)/iu;

/** The text in runs, each "E-Mail" on its own, with what a hyphen joins to it. */
export function emailRuns(text: string): ReadonlyArray<EmailRun> {
  return pipe(
    text,
    S.splitByRe(EMAIL_WORD),
    A.filter(G.isString),
    A.reject(S.isEmpty),
    A.map((part) => ({ text: part, email: EMAIL_WORD.test(part) })),
  );
}
