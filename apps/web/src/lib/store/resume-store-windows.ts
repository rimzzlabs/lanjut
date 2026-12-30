import { getResume, revisionOf } from "@lanjut/resume/db";
import { A, R } from "@mobily/ts-belt";
import { isItemShown } from "../edit-lock";
import { putResumeAnnounced } from "./announced-writes";
import { refusedStatus } from "./open-persistence";
import {
  cancelOpenResumePersist,
  openWritesSettled,
  queueOpenWrite,
} from "./persistence";
import {
  forgetParkedHistory,
  resetUndoHistory,
  useResumeStore,
} from "./resume-store";
import { syncIndexEntry } from "./resume-store-index";
import { useResumeTabsStore } from "./resume-tabs-store";
import { useSaveStatusStore } from "./save-status-store";

// What this window does when another window got to a résumé first: it wrote
// it, deleted it, or took over its editing.

/**
 * Replaces the open document with its stored copy, as a fresh open does. The
 * forms remount, and what this window had not saved is dropped.
 */
export async function reloadOpenResume(): Promise<void> {
  const current = useResumeStore.getState().open;
  if (!current) return;
  cancelOpenResumePersist();
  const stored = await getResume(current.id).catch(() => undefined);
  if (!stored) {
    useSaveStatusStore.getState().setStatus("deleted");
    return;
  }
  resetUndoHistory();
  useResumeStore.setState((state) => ({
    open: stored,
    openRevision: revisionOf(stored),
    index: syncIndexEntry(state.index, stored),
    undoEpoch: state.undoEpoch + 1,
    canUndo: false,
    canRedo: false,
  }));
  useSaveStatusStore.getState().setStatus("saved");
}

/** Writes the open document back after another window deleted it. */
export async function restoreOpenResume(): Promise<void> {
  const open = useResumeStore.getState().open;
  if (!open) return;
  cancelOpenResumePersist();
  const saved = await queueOpenWrite(() => putResumeAnnounced(open, "new"));
  const { setStatus } = useSaveStatusStore.getState();
  R.match(
    saved,
    (written) => {
      useResumeStore.setState((state) => ({
        openRevision: revisionOf(written),
        index: syncIndexEntry(state.index, written),
      }));
      setStatus("saved");
    },
    (error) => setStatus(refusedStatus(error)),
  );
}

/** Lets the open document and its undo steps go, and what it has not saved. */
export function releaseOpenResume(): void {
  cancelOpenResumePersist();
  resetUndoHistory();
  useResumeStore.setState({
    open: null,
    openRevision: 0,
    openStatus: "idle",
    canUndo: false,
    canRedo: false,
  });
  useSaveStatusStore.getState().setStatus("saved");
}

/** Closes the tab of a résumé. Its undo steps go with it. */
export function forgetTab(id: string): void {
  useResumeTabsStore.getState().close(id);
  forgetParkedHistory(id);
}

/**
 * Drops the unsaved edits of the open document. No later flush can write them,
 * and the library shows the stored copy again. A write that is already under
 * way cannot be recalled, so the stored copy is read after it.
 */
export async function discardOpenResume(): Promise<void> {
  const open = useResumeStore.getState().open;
  if (!open) return;
  if (useSaveStatusStore.getState().status === "deleted") {
    closeOpenResume();
    return;
  }
  releaseOpenResume();
  await openWritesSettled();
  await syncResumeFromDisk(open.id);
}

/**
 * Drops the open document without writing it, with its tab and its index
 * entry, after another window deleted it.
 */
export function closeOpenResume(): void {
  const open = useResumeStore.getState().open;
  if (!open) return;
  forgetTab(open.id);
  releaseOpenResume();
  useResumeStore.setState((state) => ({
    index: A.reject(state.index, (item) => item.id === open.id),
  }));
}

/** Whether the open document waits behind another page with nothing unsaved. */
function isIdleOpen(id: string): boolean {
  return (
    useResumeStore.getState().open?.id === id &&
    !isItemShown("resume", id) &&
    useSaveStatusStore.getState().status === "saved"
  );
}

/** Another window saved this résumé: its library entry follows the stored copy. */
export async function syncResumeFromDisk(id: string): Promise<void> {
  const stored = await getResume(id).catch(() => undefined);
  if (!stored) return;
  useResumeStore.setState((state) => ({
    index: syncIndexEntry(state.index, stored),
  }));
  // The editor is not on screen, so the document opens fresh on the return.
  const seen = useResumeStore.getState().openRevision;
  if (isIdleOpen(id) && revisionOf(stored) !== seen) releaseOpenResume();
}

/**
 * Another window deleted this résumé: it leaves the library and its tab
 * closes. A window that shows it asks whether to restore it, and keeps the tab
 * until then.
 */
export function forgetDeletedResume(id: string): void {
  useResumeStore.setState((state) => ({
    index: A.reject(state.index, (item) => item.id === id),
  }));
  if (isIdleOpen(id)) releaseOpenResume();
  if (useResumeStore.getState().open?.id !== id) {
    forgetTab(id);
    return;
  }
  cancelOpenResumePersist();
  useSaveStatusStore.getState().setStatus("deleted");
}
