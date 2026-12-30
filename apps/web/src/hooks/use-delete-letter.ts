import { O } from "@mobily/ts-belt";
import { useRouter } from "@/i18n/navigation";
import { letterAfter, letterOrResumeHref } from "@/lib/letter-address";
import { useLetterStore } from "@/lib/store";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";

/**
 * Deletes the letter on screen and goes on with the next one, or with the
 * résumé. The next one shows first, so the desk is never empty. A letter with
 * unsaved work goes first instead: a move would ask to save what is deleted.
 */
export function useDeleteLetter() {
  const router = useRouter();

  return async (
    letter: { id: string; resumeId: string },
    remove: () => Promise<void>,
  ): Promise<void> => {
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
