import type { Resume } from "@lanjut/resume";
import { insertTabAfter } from "../resume-tabs";
import { leaveStep } from "../unsaved-work";
import { codeReadSettled, useEditorCodeStore } from "./editor-code-store";
import { readOpenWork, useLeaveGuardStore } from "./leave-guard-store";
import { useResumeStore } from "./resume-store";
import { useResumeTabsStore } from "./resume-tabs-store";

/**
 * A draft belongs to one résumé object, and a rename makes a new one. The code
 * holds no title, so its text goes along, also when it has an error.
 */
function moveDraft(from: Resume | null): void {
  const { draft, setDraft } = useEditorCodeStore.getState();
  const to = useResumeStore.getState().open;
  if (!draft || !from || !to || to === from) return;
  if (draft.resume === from && to.id === from.id) {
    setDraft({ ...draft, resume: to });
  }
}

/** Renames a résumé from its tab. False when the new name was not saved. */
export async function renameTab(id: string, title: string): Promise<boolean> {
  await codeReadSettled();
  const before = useResumeStore.getState().open;
  const renaming = useResumeStore.getState().renameResume(id, title);
  // The open document has its new name now, before the write lands.
  moveDraft(before);
  const renamed = useResumeStore.getState().open;
  const saved = await renaming;
  if (!saved) moveDraft(renamed);
  return saved;
}

/** Copies a résumé with its latest edits, into a tab beside the original. */
export async function duplicateTab(
  id: string,
  title: string,
): Promise<Resume | undefined> {
  await codeReadSettled();
  const copy = await useResumeStore
    .getState()
    .duplicateResume(id, title)
    .catch(() => undefined);
  if (!copy) return undefined;
  useResumeTabsStore
    .getState()
    .change((ids) => insertTabAfter(ids, id, copy.id));
  return copy;
}

const SHOW_TIMEOUT_MS = 5000;

/**
 * Waits until a move to a résumé is done. False when unsaved work stops the
 * move, or when it ends on another résumé.
 */
export function whenResumeShows(id: string): Promise<boolean> {
  const from = useResumeStore.getState().open?.id;
  // The page of a missing résumé can be where the move starts.
  let leftMissing = useResumeStore.getState().openStatus !== "missing";

  function outcome(): boolean | undefined {
    const { open, openStatus } = useResumeStore.getState();
    if (useLeaveGuardStore.getState().request !== null) return false;
    if (open?.id === id) return openStatus === "ready" ? true : undefined;
    if (openStatus !== "missing") leftMissing = true;
    else if (leftMissing) return false;
    if (open && open.id !== from) return false;
    if (leaveStep(readOpenWork("resume")) === "conflict") return false;
    return undefined;
  }

  return new Promise((resolve) => {
    function finish(shows: boolean) {
      stopResume();
      stopGuard();
      clearTimeout(timer);
      resolve(shows);
    }
    function check() {
      const shows = outcome();
      if (shows !== undefined) finish(shows);
    }
    const stopResume = useResumeStore.subscribe(check);
    const stopGuard = useLeaveGuardStore.subscribe(check);
    const timer = setTimeout(() => finish(false), SHOW_TIMEOUT_MS);
    check();
  });
}
