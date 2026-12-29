import { getLetter, revisionOf } from "@lanjut/resume/db";
import { letterIndexEntry } from "@lanjut/resume/letter/letter";
import { A, R } from "@mobily/ts-belt";
import { isItemShown } from "../edit-lock";
import { putLetterAnnounced } from "./announced-writes";
import {
  releaseOpenLetter,
  resetLetterHistory,
  useLetterStore,
} from "./letter-store";
import { refusedStatus } from "./open-persistence";
import { letterPersistence } from "./persistence";
import { upsertIndexEntry } from "./resume-store-index";
import { useLetterSaveStatusStore } from "./save-status-store";

// What this window does when another window got to a letter first. The rules
// are those of the résumé (`resume-store-windows.ts`), with no tab to close.

/** Replaces the open letter with its stored copy, and drops what is unsaved. */
export async function reloadOpenLetter(): Promise<void> {
  const current = useLetterStore.getState().open;
  if (!current) return;
  letterPersistence.cancel();
  const stored = await getLetter(current.id).catch(() => undefined);
  const { setStatus } = useLetterSaveStatusStore.getState();
  if (!stored) {
    setStatus("deleted");
    return;
  }
  resetLetterHistory();
  useLetterStore.setState((state) => ({
    open: stored,
    openRevision: revisionOf(stored),
    index: upsertIndexEntry(state.index, letterIndexEntry(stored)),
    undoEpoch: state.undoEpoch + 1,
    canUndo: false,
    canRedo: false,
  }));
  setStatus("saved");
}

/** Writes the open letter back after another window deleted it. */
export async function restoreOpenLetter(): Promise<void> {
  const open = useLetterStore.getState().open;
  if (!open) return;
  letterPersistence.cancel();
  const saved = await letterPersistence.queueWrite(() =>
    putLetterAnnounced(open, "new"),
  );
  const { setStatus } = useLetterSaveStatusStore.getState();
  R.match(
    saved,
    (written) => {
      useLetterStore.setState((state) => ({
        openRevision: revisionOf(written),
        index: upsertIndexEntry(state.index, letterIndexEntry(written)),
      }));
      setStatus("saved");
    },
    (error) => setStatus(refusedStatus(error)),
  );
}

/** Drops the open letter after another window deleted it. */
export function closeOpenLetter(): void {
  const open = useLetterStore.getState().open;
  if (!open) return;
  releaseOpenLetter();
  useLetterStore.setState((state) => ({
    index: A.reject(state.index, (item) => item.id === open.id),
  }));
}

/** Drops the unsaved edits. The library then shows the stored copy again. */
export async function discardOpenLetter(): Promise<void> {
  const open = useLetterStore.getState().open;
  if (!open) return;
  if (useLetterSaveStatusStore.getState().status === "deleted") {
    closeOpenLetter();
    return;
  }
  releaseOpenLetter();
  await letterPersistence.settled();
  await syncLetterFromDisk(open.id);
}

/** Whether the open letter waits behind another page with nothing unsaved. */
function isIdleOpen(id: string): boolean {
  return (
    useLetterStore.getState().open?.id === id &&
    !isItemShown("letter", id) &&
    useLetterSaveStatusStore.getState().status === "saved"
  );
}

/** Another window saved this letter: its library entry follows. */
export async function syncLetterFromDisk(id: string): Promise<void> {
  const stored = await getLetter(id).catch(() => undefined);
  if (!stored) return;
  useLetterStore.setState((state) => ({
    index: upsertIndexEntry(state.index, letterIndexEntry(stored)),
  }));
  const seen = useLetterStore.getState().openRevision;
  if (isIdleOpen(id) && revisionOf(stored) !== seen) releaseOpenLetter();
}

/** Another window deleted this letter. A window that shows it asks first. */
export function forgetDeletedLetter(id: string): void {
  useLetterStore.setState((state) => ({
    index: A.reject(state.index, (item) => item.id === id),
  }));
  if (isIdleOpen(id)) releaseOpenLetter();
  if (useLetterStore.getState().open?.id !== id) return;
  letterPersistence.cancel();
  useLetterSaveStatusStore.getState().setStatus("deleted");
}
