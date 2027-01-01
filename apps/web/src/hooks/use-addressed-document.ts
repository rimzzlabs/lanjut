import { useEffect, useEffectEvent } from "react";
import type { OpenResult } from "@/lib/store/resume-store-state";

interface AddressedDocument {
  /** The id in the address. */
  id: string | undefined;
  open: (id: string) => Promise<OpenResult>;
  flush: () => Promise<void>;
  /** The open document could not be saved, so it stays. */
  onBlocked: () => void;
}

/**
 * Loads the document addressed by the URL into its store and keeps it in sync
 * with navigation: opens on mount / id change (`open` flushes the previously
 * open document itself, and the address goes back to that one if its save does
 * not land) and flushes pending writes when leaving the editor. `AppProviders`
 * owns the page-lifecycle flush listeners. Synchronizing the store with the
 * route and IndexedDB is a legitimate external-system effect.
 */
export function useAddressedDocument(document: AddressedDocument) {
  const { id, open, flush } = document;
  // The router object is new on each render, and only the id opens a document.
  const goBack = useEffectEvent(() => document.onBlocked());

  useEffect(() => {
    if (!id) return;
    void open(id).then((result) => {
      if (result === "blocked") goBack();
    });
  }, [id, open]);

  // On unmount, only flush pending writes; never clear the open document.
  // Clearing it here races with the reopen effect (and React StrictMode's
  // remount): the async clear can land after `open` has already skipped an
  // unchanged id, stranding the store empty and the preview stuck loading.
  useEffect(() => {
    return () => {
      void flush();
    };
  }, [flush]);
}
