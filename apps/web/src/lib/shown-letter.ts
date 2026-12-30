let shown: string | null = null;

/**
 * The cover letter on screen in this window. It has no edit lock of its own,
 * because the lock of its résumé covers it. Call the returned function when its
 * view closes.
 */
export function showLetter(id: string): () => void {
  shown = id;
  return () => {
    if (shown === id) shown = null;
  };
}

export function isLetterShown(id: string): boolean {
  return shown === id;
}
