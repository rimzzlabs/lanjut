import { A, O, pipe, S } from "@mobily/ts-belt";
import { levenshteinSubstring } from "./levenshtein";
import type { ResumeIndexEntry } from "./types";

/** Share of the query length allowed as edit errors before a title is rejected. */
const ERROR_TOLERANCE = 0.4;

/**
 * The closest saved résumé to a requested id that no longer resolves, the
 * "did you mean" candidate for mangled or truncated editor links. Distance is
 * measured on ids (the only signal a broken URL carries); anything beyond
 * tolerance returns undefined, so a genuinely deleted résumé suggests nothing.
 */
export function nearestResumeById(
  index: readonly ResumeIndexEntry[],
  missingId: string,
): ResumeIndexEntry | undefined {
  const query = pipe(missingId, S.trim, S.toLowerCase);
  if (S.isEmpty(query)) return undefined;

  const threshold = Math.floor(S.length(query) * ERROR_TOLERANCE);

  return pipe(
    index,
    A.map((entry) => ({
      entry,
      distance: levenshteinSubstring(query, S.toLowerCase(entry.id)),
    })),
    A.filter((scored) => scored.distance <= threshold),
    A.sortBy((scored) => scored.distance),
    A.head,
    O.map((scored) => scored.entry),
    O.toUndefined,
  );
}

/**
 * Filter the Library index by a fuzzy title match, ranked best-first. An empty
 * query passes the list through untouched. Otherwise each title is scored by its
 * Levenshtein substring distance to the query; titles within tolerance are kept
 * and ordered by ascending distance (exact substring hits first), preserving the
 * incoming newest-first order for ties.
 */
export function filterResumeIndex<T extends ResumeIndexEntry>(
  index: readonly T[],
  rawQuery: string,
  textOf: (entry: T) => string = (entry) => entry.title,
): readonly T[] {
  const query = pipe(rawQuery, S.trim, S.toLowerCase);
  if (S.isEmpty(query)) return index;

  const threshold = Math.floor(S.length(query) * ERROR_TOLERANCE);

  return pipe(
    index,
    A.map((entry) => ({
      entry,
      distance: levenshteinSubstring(query, S.toLowerCase(textOf(entry))),
    })),
    A.filter((scored) => scored.distance <= threshold),
    A.sortBy((scored) => scored.distance),
    A.map((scored) => scored.entry),
  );
}

export type ResumeSort = "edited" | "name";

export const RESUME_SORTS: ResumeSort[] = ["edited", "name"];

/** The library order: newest edit first (the index order), or by title. */
export function sortResumeIndex(
  index: readonly ResumeIndexEntry[],
  sort: ResumeSort,
): readonly ResumeIndexEntry[] {
  if (sort === "edited") return index;
  return A.sort(index, (a, b) => a.title.localeCompare(b.title));
}
