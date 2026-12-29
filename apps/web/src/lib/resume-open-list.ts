import type { ResumeIndexEntry } from "@lanjut/resume";
import { A, N, pipe, S } from "@mobily/ts-belt";
import type { TabIds } from "./resume-tabs";

/** More résumés than this to choose from, and the list has a search field. */
const SEARCH_ABOVE = 7;

export interface OpenListItem {
  entry: ResumeIndexEntry;
  /** It has a tab, so a click goes there. */
  open: boolean;
}

interface OpenListParams {
  /** The saved résumés of the active profile. */
  resumes: ReadonlyArray<ResumeIndexEntry>;
  tabs: TabIds;
  query: string;
}

export interface OpenList {
  items: ReadonlyArray<OpenListItem>;
  searchable: boolean;
  /** Why no résumé shows, if none does and there is something to say. */
  empty: "all-open" | "no-match" | null;
}

function emptyReason(
  params: OpenListParams,
  searching: boolean,
): OpenList["empty"] {
  if (searching) return "no-match";
  return A.isEmpty(params.resumes) ? null : "all-open";
}

/**
 * What the menu of the "+" offers: the résumés with no tab, the last edited
 * first. A search looks through the open ones too.
 */
export function openList(params: OpenListParams): OpenList {
  const { resumes, tabs } = params;
  const query = pipe(params.query, S.trim, S.toLowerCase);
  const searching = S.isNotEmpty(query);
  const all = pipe(
    resumes,
    A.sort((a, b) => b.updatedAt.localeCompare(a.updatedAt)),
    A.map((entry) => ({ entry, open: A.includes(tabs, entry.id) })),
  );
  const closed = A.reject(all, (item) => item.open);
  const found = A.filter(all, (item) =>
    pipe(item.entry.title, S.toLowerCase, S.includes(query)),
  );
  const items = searching ? found : closed;
  return {
    items,
    searchable: N.gt(A.length(closed), SEARCH_ABOVE),
    empty: A.isEmpty(items) ? emptyReason(params, searching) : null,
  };
}

/** The row that an arrow key goes to, from end to end and around. */
export function rowAfterKey(
  key: string,
  current: number,
  count: number,
): number | null {
  if (count === 0) return null;
  if (key === "ArrowDown") return (current + 1) % count;
  if (key === "ArrowUp") return current <= 0 ? count - 1 : current - 1;
  return null;
}
