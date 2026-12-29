import { A, D, O, pipe, S } from "@mobily/ts-belt";

/** The left edge of each tab on the screen, by id. */
export type TabPlaces = Readonly<Record<string, number>>;

export interface TabGlide {
  id: string;
  /** Where the glide starts, from the new place of the tab. */
  from: number;
}

/** The tabs that are somewhere else now. Less than 1px is rounding. */
export function tabGlides(
  before: TabPlaces,
  after: TabPlaces,
): ReadonlyArray<TabGlide> {
  return pipe(
    D.toPairs(after),
    A.filterMap(([id, place]) =>
      pipe(
        O.fromNullable(before[id]),
        O.map((old) => ({ id, from: old - place })),
        O.filter((glide) => Math.abs(glide.from) >= 1),
      ),
    ),
  );
}

/** Reads a time token. A build can write 200ms as .2s. */
export function toMilliseconds(time: string): number {
  const text = S.trim(time);
  const value = Number.parseFloat(text);
  if (Number.isNaN(value)) return 0;
  return S.endsWith(text, "ms") ? value : value * 1000;
}
