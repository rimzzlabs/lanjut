/** Cuts a list in groups. A group starts at each item that `starts` picks. */
export function cutWhere<T>(
  items: ReadonlyArray<T>,
  starts: (item: T, before: T) => boolean,
): ReadonlyArray<ReadonlyArray<T>> {
  const cuts = items.flatMap((item, index) =>
    index === 0 || starts(item, items[index - 1]) ? [index] : [],
  );
  return cuts.map((from, index) => items.slice(from, cuts[index + 1]));
}
