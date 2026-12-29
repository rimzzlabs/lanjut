const AFTER_HEADER = 24;
const BETWEEN = 16;

/** The space above a part, the same steps that a résumé has between its blocks. */
export function letterGap(index: number): number {
  if (index === 0) return 0;
  return index === 1 ? AFTER_HEADER : BETWEEN;
}
