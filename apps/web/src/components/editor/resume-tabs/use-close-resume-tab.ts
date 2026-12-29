import { O } from "@mobily/ts-belt";
import { useEditorId } from "@/hooks/use-editor-id";
import { useRouter } from "@/i18n/navigation";
import {
  hrefAfterLeaving,
  lostFocus,
  nextTab,
  tabFocusTarget,
} from "@/lib/resume-tab-actions";
import { useResumeStore } from "@/lib/store";
import { guardClose } from "@/lib/store/leave-guard-store";
import { forgetTab, releaseOpenResume } from "@/lib/store/resume-store-windows";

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
    // Back must not open the closed tab again.
    await router.replace(href);
    // The next tab takes the place of this résumé once it is loaded. After the
    // last tab nothing does, so the résumé goes here.
    const stays = useResumeStore.getState().open?.id === id;
    if (O.isNone(next) && stays) releaseOpenResume();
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
