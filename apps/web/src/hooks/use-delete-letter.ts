import { O } from "@mobily/ts-belt";
import { useEditorAddress } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import { letterAfter, letterOrResumeHref } from "@/lib/letter-address";
import { useLetterStore } from "@/lib/store";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";

/**
 * Deletes a letter. One that is not on screen goes, and nothing else changes.
 * After the one on screen comes the next one, or the résumé. That shows first,
 * so the desk is never empty. A letter with unsaved work goes first instead: a
 * move would ask to save what is deleted.
 */
export function useDeleteLetter() {
  const router = useRouter();
  const shownId = useEditorAddress()?.letterId;

  return async (
    letter: { id: string; resumeId: string },
    remove: () => Promise<void>,
  ): Promise<void> => {
    if (letter.id !== shownId) return remove();
    const { index, openLetter } = useLetterStore.getState();
    const next = letterAfter(index, letter);
    const href = letterOrResumeHref(next, letter.resumeId);
    if (useLetterSaveStatusStore.getState().status !== "saved") {
      await remove();
      await router.replace(href);
      return;
    }
    await router.replace(href);
    if (O.isSome(next)) await openLetter(next.id, next.resumeId);
    await remove();
  };
}
