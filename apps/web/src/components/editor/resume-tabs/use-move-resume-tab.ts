import { A, O, pipe } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useEditorId } from "@/hooks/use-editor-id";
import { readVisibleTabs, tabFocusTarget } from "@/lib/resume-tab-actions";
import { moveTab, type TabStep, tabBeside } from "@/lib/resume-tabs";
import { useResumeTabsStore } from "@/lib/store";
import { readResumeTitle } from "./use-resume-tabs";
import type { TabGlider } from "./use-tab-glide";

/** Changes the order of the tabs. No résumé opens, closes, or saves. */
export function useMoveResumeTab(glider: TabGlider) {
  const editorId = useEditorId();
  const t = useTranslations("editor.resumeTabs");
  /** The last move, for a screen reader. */
  const [message, setMessage] = useState("");

  /** Gives a tab the place of another one. False when nothing moved. */
  function moveTo(id: string, target: string): boolean {
    const { change, ids } = useResumeTabsStore.getState();
    const visible = readVisibleTabs(editorId);
    change((current) => moveTab(current, visible, id, target));
    if (useResumeTabsStore.getState().ids === ids) return false;
    const moved = readVisibleTabs(editorId);
    setMessage(
      t("moved", {
        title: readResumeTitle(id),
        position:
          O.getWithDefault(
            A.getIndexBy(moved, (item) => item === id),
            0,
          ) + 1,
        total: A.length(moved),
      }),
    );
    return true;
  }

  /** Moves a tab one place, from its menu or the keyboard. It keeps the focus. */
  function moveBy(id: string, step: TabStep) {
    const target = tabBeside(readVisibleTabs(editorId), id, step);
    if (O.isNone(target)) return;
    glider.remember(id, true);
    if (!moveTo(id, target)) {
      glider.forget();
      return;
    }
    requestAnimationFrame(() => {
      pipe(
        O.fromNullable(tabFocusTarget(O.Some(id))),
        // The glide brings the tab into view.
        O.tap((link) => link.focus({ preventScroll: true })),
      );
    });
  }

  return { message, moveTo, moveBy };
}
