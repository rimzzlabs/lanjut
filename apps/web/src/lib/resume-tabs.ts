import {
  type Profile,
  type ResumeIndexEntry,
  resolveResumeProfileId,
} from "@lanjut/resume";
import { A, G, O, pipe } from "@mobily/ts-belt";

/** The résumés open in this window, by id, in the order of their tabs. */
export type TabIds = ReadonlyArray<string>;

/** A résumé has one tab: opening it again keeps the tab where it is. */
export function addTab(ids: TabIds, id: string): TabIds {
  if (A.includes(ids, id)) return ids;
  return A.append(ids, id);
}

/** Puts the tab of a copy right after the one of its original. */
export function insertTabAfter(
  ids: TabIds,
  original: string,
  id: string,
): TabIds {
  if (A.includes(ids, id)) return ids;
  return pipe(
    A.getIndexBy(ids, (item) => item === original),
    O.match(
      (index) => A.insertAt(ids, index + 1, id),
      () => A.append(ids, id),
    ),
  );
}

export function removeTab(ids: TabIds, id: string): TabIds {
  if (!A.includes(ids, id)) return ids;
  return A.reject(ids, (item) => item === id);
}

/** Drops the tabs of résumés that no longer exist. */
export function keepTabs(ids: TabIds, existing: TabIds): TabIds {
  const kept = A.filter(ids, (id) => A.includes(existing, id));
  return A.length(kept) === A.length(ids) ? ids : kept;
}

/** The tabs that storage holds. Anything else than a list of ids is dropped. */
export function readTabs(stored: unknown): TabIds {
  if (!G.isArray(stored)) return [];
  return pipe(stored as ReadonlyArray<unknown>, A.filter(G.isString), A.uniq);
}

/** The tab that takes over when `id` closes: the one on its right, else on its left. */
export function neighborTab(ids: TabIds, id: string): O.Option<string> {
  return pipe(
    A.getIndexBy(ids, (item) => item === id),
    O.flatMap((index) => {
      const right = A.get(ids, index + 1);
      if (O.isSome(right) || index === 0) return right;
      return A.get(ids, index - 1);
    }),
  );
}

/** One place to the left, or one to the right. */
export type TabStep = -1 | 1;

/** The tab at the given side of `id`. None at an end of the row. */
export function tabBeside(
  visible: TabIds,
  id: string,
  step: TabStep,
): O.Option<string> {
  return pipe(
    A.getIndexBy(visible, (item) => item === id),
    O.map((index) => index + step),
    O.filter((index) => index >= 0),
    O.flatMap((index) => A.get(visible, index)),
  );
}

/**
 * Gives `id` the place of `target`, and the tabs between them move over by one.
 * Only the visible tabs change places: a hidden tab, of another profile, keeps
 * its own. A tab that closed in the meantime changes nothing.
 */
export function moveTab(
  ids: TabIds,
  visible: TabIds,
  id: string,
  target: string,
): TabIds {
  const shown = A.filter(ids, (item) => A.includes(visible, item));
  const place = A.getIndexBy(shown, (item) => item === target);
  if (id === target || !A.includes(shown, id) || O.isNone(place)) return ids;
  const moved = pipe(
    shown,
    A.reject((item) => item === id),
    A.insertAt(place, id),
  );
  return A.map(ids, (item) =>
    pipe(
      A.getIndexBy(shown, (other) => other === item),
      O.flatMap((index) => A.get(moved, index)),
      O.getWithDefault(item),
    ),
  );
}

interface VisibleTabsParams {
  ids: TabIds;
  index: ReadonlyArray<ResumeIndexEntry>;
  profiles: ReadonlyArray<Profile>;
  activeProfileId: string;
  /** The résumé in the address, which keeps its tab in every profile. */
  editorId: string | undefined;
  /** The open document. It can outlive its library entry after a delete elsewhere. */
  openId: string | undefined;
}

/**
 * The tabs to show: those of the active profile, like every list of résumés,
 * and the one on screen. The tabs of the other profiles stay open and come
 * back with their profile.
 */
export function visibleTabs(params: VisibleTabsParams): TabIds {
  const { ids, index, profiles, activeProfileId, editorId, openId } = params;
  return A.filter(ids, (id) => {
    if (id === openId && id === editorId) return true;
    const entry = A.find(index, (item) => item.id === id);
    if (O.isNone(entry)) return false;
    if (id === editorId) return true;
    const owner = resolveResumeProfileId(entry.profileId, profiles);
    return owner === activeProfileId;
  });
}
