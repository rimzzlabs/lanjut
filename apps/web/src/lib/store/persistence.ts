import type { Resume } from "@lanjut/resume";
import type { PutResumeError } from "@lanjut/resume/db";
import { A, F, R } from "@mobily/ts-belt";
import { putResumeAnnounced } from "./announced-writes";
import { type SaveStatus, useSaveStatusStore } from "./save-status-store";

/** The open résumé and the stored revision this window read or last wrote. */
export interface OpenCopy {
  resume: Resume;
  revision: number;
}

/**
 * The persist target is read lazily so this module and the store don't import
 * each other circularly; the store registers it at init.
 */
interface OpenPersistTarget {
  read: () => OpenCopy | null;
  /** Records a write that landed, so the next one expects its revision. */
  wrote: (written: Resume) => void;
}

function noOpenCopy(): OpenCopy | null {
  return null;
}

let target: OpenPersistTarget = { read: noOpenCopy, wrote: F.ignore };

export function setOpenPersistTarget(next: OpenPersistTarget): void {
  target = next;
}

const REFUSED_STATUS: Record<PutResumeError, SaveStatus> = {
  "newer-schema": "outdated",
  changed: "changed",
  deleted: "deleted",
};

/** The save status that a refused write leaves. */
export function refusedStatus(error: PutResumeError): SaveStatus {
  return REFUSED_STATUS[error];
}

/** Only a refresh or a choice ends these, so a further edit keeps them. */
const BLOCKED_STATUSES: ReadonlyArray<SaveStatus> = [
  "outdated",
  "changed",
  "deleted",
];

// Each write expects the revision that the one before it wrote, so writes of
// the open résumé run one after another, never side by side.
let queue: Promise<unknown> = Promise.resolve();

/** Runs a write of the open résumé after every write queued before it. */
export function queueOpenWrite<T>(task: () => Promise<T>): Promise<T> {
  const run = queue.then(task);
  queue = run.catch(F.ignore);
  return run;
}

// Writes of the open résumé that are queued or under way.
let writes = 0;

/** A write that lands is the last word only if no later edit waits for its own. */
function isLastWrite(): boolean {
  return !isPersistPending() && writes <= 1;
}

function writeOpen(): Promise<void> {
  const open = target.read();
  if (!open) return Promise.resolve();
  // The person can leave the résumé while its write is under way. The status
  // then belongs to the next one.
  const isStillOpen = () => target.read()?.resume.id === open.resume.id;
  const setStatus = (status: SaveStatus) => {
    if (isStillOpen()) useSaveStatusStore.getState().setStatus(status);
  };
  const landed = () => {
    if (!isLastWrite()) setStatus("saving");
    else if (isStillOpen()) useSaveStatusStore.getState().confirmSaved();
  };
  return putResumeAnnounced(open.resume, open.revision).then(
    (result) =>
      R.match(
        result,
        (written) => {
          target.wrote(written);
          landed();
        },
        (error) => setStatus(refusedStatus(error)),
      ),
    () => setStatus("failed"),
  );
}

function persistOpenNow(): Promise<void> {
  writes += 1;
  return queueOpenWrite(writeOpen).finally(() => {
    writes -= 1;
  });
}

/**
 * The single debounced whole-document write. Edits to the open Resume
 * schedule this; it collapses a burst of edits into one IndexedDB put ~500ms
 * after the last change. Leading is off so the first keystroke doesn't write.
 */
const controlled = F.makeControlledDebounce(
  () => {
    void persistOpenNow();
  },
  { delay: 500, leading: false },
);

// While the person decides what happens to unsaved work, its write waits.
let paused = false;
let waiting = false;

function isPersistPending(): boolean {
  return controlled.isScheduled() || waiting;
}

function schedulePersist(): void {
  if (paused) waiting = true;
  else controlled.schedule();
}

/** Holds the pending write back until `resumeOpenResumePersist`, or a flush. */
export function pauseOpenResumePersist(): void {
  paused = true;
  if (!controlled.isScheduled()) return;
  controlled.cancel();
  waiting = true;
}

export function resumeOpenResumePersist(): void {
  paused = false;
  if (!waiting) return;
  waiting = false;
  controlled.schedule();
}

export function scheduleOpenResumePersist(): void {
  const { status, setStatus } = useSaveStatusStore.getState();
  if (!A.includes(BLOCKED_STATUSES, status)) setStatus("saving");
  schedulePersist();
}

/** Drops a pending write, when the open résumé is replaced or closed unsaved. */
export function cancelOpenResumePersist(): void {
  waiting = false;
  controlled.cancel();
}

/**
 * Flush a pending write immediately; called on resume-switch and page-hide so
 * the worst-case loss window stays bounded to edits made after the last flush.
 */
export async function flushOpenResumePersist(): Promise<void> {
  if (!isPersistPending()) return;
  cancelOpenResumePersist();
  await persistOpenNow();
}

/** Resolves once no write of the open résumé is queued or under way. */
export async function openWritesSettled(): Promise<void> {
  await queue;
}

/**
 * Writes what is not saved and waits for every write under way. A write that
 * failed is tried again. The save status then says whether the work landed.
 */
export async function settleOpenResumePersist(): Promise<void> {
  const failed = useSaveStatusStore.getState().status === "failed";
  if (failed || isPersistPending()) {
    cancelOpenResumePersist();
    await persistOpenNow();
    return;
  }
  await openWritesSettled();
}

/**
 * Register the page-lifecycle flush safety net. Returns a cleanup. Intended to be
 * called once from a client provider effect; synchronizing with the browser's
 * lifecycle is a legitimate external-system effect.
 */
export function registerResumeFlushListeners(): () => void {
  const onVisibilityChange = () => {
    if (document.visibilityState === "hidden") void flushOpenResumePersist();
  };
  const onPageHide = () => {
    void flushOpenResumePersist();
  };

  window.addEventListener("visibilitychange", onVisibilityChange);
  window.addEventListener("pagehide", onPageHide);

  return () => {
    window.removeEventListener("visibilitychange", onVisibilityChange);
    window.removeEventListener("pagehide", onPageHide);
  };
}
