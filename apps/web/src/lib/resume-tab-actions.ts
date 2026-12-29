import { O } from "@mobily/ts-belt";
import { neighborTab, type TabIds, visibleTabs } from "./resume-tabs";
import { editorHref, WORKSPACE_PATHNAME } from "./routes";
import { selectActiveProfile, useProfileStore } from "./store/profile-store";
import { useResumeStore } from "./store/resume-store";
import { useResumeTabsStore } from "./store/resume-tabs-store";

/** The tabs on screen while the editor shows `editorId`, read outside React. */
export function readVisibleTabs(editorId: string | undefined): TabIds {
  const { index, open } = useResumeStore.getState();
  const profileState = useProfileStore.getState();
  return visibleTabs({
    ids: useResumeTabsStore.getState().ids,
    index,
    profiles: profileState.profiles,
    activeProfileId: selectActiveProfile(profileState).id,
    editorId,
    openId: open?.id,
  });
}

/** The tab to go on with when `id` leaves the bar, if one stays. */
export function nextTab(
  id: string,
  editorId: string | undefined,
): O.Option<string> {
  return neighborTab(readVisibleTabs(editorId), id);
}

/** Where the editor goes when the résumé it shows leaves: the next tab, else the library. */
export function hrefAfterLeaving(id: string): string {
  return O.mapWithDefault(nextTab(id, id), WORKSPACE_PATHNAME, editorHref);
}

/** The link of a tab in the bar, or the page when that tab is gone. */
export function tabFocusTarget(id: O.Option<string>): HTMLElement | null {
  const link = O.mapNullable(id, (value) =>
    document.querySelector<HTMLElement>(
      `[data-resume-tab="${CSS.escape(value)}"]`,
    ),
  );
  if (O.isSome(link)) return link;
  return document.querySelector<HTMLElement>("[data-app-panel]");
}

/** The focus was in the tab that closed, or a dialog about it took it away. */
export function lostFocus(id: string): boolean {
  const active = document.activeElement;
  if (!active || active === document.body) return true;
  const link = tabFocusTarget(O.Some(id));
  return link?.parentElement?.contains(active) ?? false;
}
