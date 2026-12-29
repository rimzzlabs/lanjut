import { O } from "@mobily/ts-belt";
import { useEditorId } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import {
  hrefAfterLeaving,
  nextTab,
  tabFocusTarget,
} from "@/lib/resume-tab-actions";
import { useResumeStore } from "@/lib/store";
import { guardClose } from "@/lib/store/leave-guard-store";
import { forgetTab, releaseOpenResume } from "@/lib/store/resume-store-windows";

/** The focus was in the tab that closed, or a dialog about it took it away. */
function lostFocus(id: string): boolean {
  const active = document.activeElement;
  if (!active || active === document.body) return true;
  const link = tabFocusTarget(O.Some(id));
  return link?.parentElement?.contains(active) ?? false;
}

/**
 * Closes a tab. The résumé stays in the library. A background tab is always
 * saved, so it closes at once. The tab on screen asks first when its work is
 * not saved, and its neighbor takes over.
 */
export function useCloseResumeTab() {
  const editorId = useEditorId();
  const router = useRouter();

  function closeBackground(id: string) {
    const next = nextTab(id, editorId);
    const moveFocus = lostFocus(id);
    forgetTab(id);
    if (moveFocus) tabFocusTarget(next)?.focus();
  }

  async function closeActive(id: string) {
    const next = nextTab(id, id);
    const href = hrefAfterLeaving(id);
    forgetTab(id);
    if (useResumeStore.getState().open?.id === id) releaseOpenResume();
    // Back must not open the closed tab again.
    await router.replace(href);
    // A dialog that asked first lets the page go only once it is off screen.
    requestAnimationFrame(() => tabFocusTarget(next)?.focus());
  }

  return function close(id: string) {
    if (id !== editorId) {
      closeBackground(id);
      return;
    }
    void guardClose(() => closeActive(id));
  };
}
