import { S } from "@mobily/ts-belt";
import { useEffect, useState } from "react";

interface StoredDocumentParams<T> {
  id: string;
  updatedAt: string;
  /** Reads the document from IndexedDB. A function of a module. */
  read: (id: string) => Promise<T | undefined>;
}

/**
 * Loads one full document from IndexedDB for read-only display (card
 * thumbnails, the template preview). Reading IndexedDB is an external-system
 * effect; `updatedAt` keys the fetch so the document is re-read when the index
 * reports a newer write. An empty id loads nothing, and a document read for an
 * earlier id never shows for a new one.
 */
export function useStoredDocument<T extends { id: string }>(
  params: StoredDocumentParams<T>,
): T | null {
  const { id, updatedAt, read } = params;
  const [document, setDocument] = useState<T | null>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `updatedAt` is a deliberate re-fetch trigger; the id alone doesn't change when the document is edited.
  useEffect(() => {
    if (S.isEmpty(id)) return;
    let cancelled = false;
    void read(id)
      .catch(() => undefined)
      .then((stored) => {
        if (!cancelled) setDocument(stored ?? null);
      });
    return () => {
      cancelled = true;
    };
  }, [id, updatedAt, read]);

  if (document?.id !== id) return null;
  return document;
}
