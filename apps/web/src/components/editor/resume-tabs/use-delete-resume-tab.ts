import { useEditorId } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import {
  hrefAfterLeaving,
  lostFocus,
  nextTab,
  tabFocusTarget,
} from "@/lib/resume-tab-actions";
import { codeReadSettled } from "@/lib/store/editor-code-store";

/**
 * Deletes a résumé from its tab. `remove` deletes it and offers Undo, and it
 * drops the pending write first. When the résumé is on screen, the next tab
 * takes over, or the library after the last one.
 */
export function useDeleteResumeTab() {
  const editorId = useEditorId();
  const router = useRouter();

  return async function deleteTab(id: string, remove: () => Promise<void>) {
    const next = nextTab(id, editorId);
    const href = hrefAfterLeaving(id);
    // Undo brings back the last text that the code holds, too.
    await codeReadSettled();
    try {
      await remove();
    } finally {
      if (id === editorId) await router.replace(href);
    }
    requestAnimationFrame(() => {
      if (lostFocus(id)) tabFocusTarget(next)?.focus();
    });
  };
}
