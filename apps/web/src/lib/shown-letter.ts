interface ShownLetter {
  id: string;
  /** When it came on screen, in milliseconds. */
  since: number;
}

let shown: ShownLetter | null = null;

/**
 * The cover letter on screen in this window. It has no edit lock of its own,
 * because the lock of its résumé covers it. Call the returned function when its
 * view closes.
 */
export function showLetter(id: string): () => void {
  const current = { id, since: Date.now() };
  shown = current;
  return () => {
    if (shown === current) shown = null;
  };
}

export function isLetterShown(id: string): boolean {
  return shown?.id === id;
}

/** Since when this letter is on screen. Never, when it is not. */
export function letterShownSince(id: string): number {
  return shown?.id === id ? shown.since : Number.POSITIVE_INFINITY;
}
