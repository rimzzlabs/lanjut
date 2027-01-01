import { A, G, pipe, S } from "@mobily/ts-belt";

/** Joins the parts that hold text, skipping empty and missing ones. */
export function joinPresent(
  parts: ReadonlyArray<string | undefined>,
  separator: string,
) {
  return pipe(
    parts,
    A.filter(G.isString),
    A.reject(S.isEmpty),
    A.join(separator),
  );
}

/**
 * A text as a search compares it: no case and no accents, so "resume" finds
 * "Résumé". Use it on the query and on the text.
 */
export function searchable(text: string): string {
  return pipe(
    text.normalize("NFD"),
    S.replaceByRe(/\p{Diacritic}/gu, ""),
    S.toLowerCase,
  );
}
