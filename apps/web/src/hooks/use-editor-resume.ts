import { useEffect, useEffectEvent } from "react";
import { useEditorId } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { useResumeStore } from "@/lib/store";

/**
 * Loads the résumé addressed by the URL into the store and keeps it in sync
 * with navigation: opens on mount / id change (`openResume` flushes the
 * previously open document itself, and the address goes back to that one if its
 * save does not land) and flushes pending writes when leaving the
 * editor. `AppProviders` owns the page-lifecycle flush listeners. Synchronizing
 * the store with the route and IndexedDB is a legitimate external-system effect.
 */
export function useEditorResume() {
  const id = useEditorId();
  const openResume = useResumeStore((state) => state.openResume);
  const flush = useResumeStore((state) => state.flush);
  const openStatus = useResumeStore((state) => state.openStatus);

  const router = useRouter();
  // The router object is new on each render, and only the id opens a résumé.
  const goBack = useEffectEvent(() => {
    const open = useResumeStore.getState().open;
    if (open) void router.replace(editorHref(open.id));
  });

  useEffect(() => {
    if (!id) return;
    void openResume(id).then((result) => {
      if (result === "blocked") goBack();
    });
  }, [id, openResume]);

  // On unmount, only flush pending writes; never clear the open document.
  // Clearing it here races with the reopen effect (and React StrictMode's
  // remount): the async clear can land after `openResume` has already skipped an
  // unchanged id, stranding the store empty and the preview stuck loading.
  useEffect(() => {
    return () => {
      void flush();
    };
  }, [flush]);

  return openStatus;
}
