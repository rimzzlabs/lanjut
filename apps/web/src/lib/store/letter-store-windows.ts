import { getLetter, revisionOf } from "@lanjut/resume/db";
import { letterIndexEntry } from "@lanjut/resume/letter/letter";
import { A, R } from "@mobily/ts-belt";
import { isLetterShown } from "../shown-letter";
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
// are those of the résumé (`resume-store-windows.ts`), with no tab to close. The
// edit lock is the one of the résumé, and it covers its letters.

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

/** Reads the open letter again when it belongs to this résumé. */
export async function reloadLetterOf(resumeId: string): Promise<void> {
  if (useLetterStore.getState().open?.resumeId === resumeId) {
    await reloadOpenLetter();
  }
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

/** Writes the open letter back after its résumé came back, if it went along. */
export async function restoreLetterOf(resumeId: string): Promise<void> {
  const isOfResume =
    useLetterStore.getState().open?.resumeId === resumeId &&
    useLetterSaveStatusStore.getState().status === "deleted";
  if (isOfResume) await restoreOpenLetter();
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

/** Drops the unsaved edits. The lists then show the stored copy again. */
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
    !isLetterShown(id) &&
    useLetterSaveStatusStore.getState().status === "saved"
  );
}

/** Another window saved this letter: its entry in the lists follows. */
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
