import type { PutResumeError } from "@lanjut/resume/db";
import { A, F, R } from "@mobily/ts-belt";
import type { SaveStatus, SaveStatusStore } from "./save-status-store";

/** The open document and the stored revision this window read or last wrote. */
export interface OpenCopy<T> {
  document: T;
  revision: number;
}

/**
 * The persist target is read lazily so this module and the store don't import
 * each other circularly; the store registers it at init.
 */
interface OpenPersistTarget<T> {
  read: () => OpenCopy<T> | null;
  /** Records a write that landed, so the next one expects its revision. */
  wrote: (written: T) => void;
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

interface OpenPersistenceParams<T> {
  put: (document: T, revision: number) => Promise<R.Result<T, PutResumeError>>;
  statusStore: SaveStatusStore;
}

/**
 * Saves the one open document of a kind: a debounced write of the whole
 * document, one at a time, each on the revision that the one before it wrote.
 * The résumé and the cover letter each have their own.
 */
export function createOpenPersistence<T extends { id: string }>(
  params: OpenPersistenceParams<T>,
) {
  const { put, statusStore } = params;
  let target: OpenPersistTarget<T> = { read: () => null, wrote: F.ignore };

  // Each write expects the revision that the one before it wrote, so writes of
  // the open document run one after another, never side by side.
  let queue: Promise<unknown> = Promise.resolve();
  // Writes of the open document that are queued or under way.
  let writes = 0;
  // While the person decides what happens to unsaved work, its write waits.
  let paused = false;
  let waiting = false;

  /** Runs a write of the open document after every write queued before it. */
  function queueWrite<V>(task: () => Promise<V>): Promise<V> {
    const run = queue.then(task);
    queue = run.catch(F.ignore);
    return run;
  }

  /** A write that lands is the last word only if no later edit waits for its own. */
  function isLastWrite(): boolean {
    return !isPending() && writes <= 1;
  }

  function writeOpen(): Promise<void> {
    const open = target.read();
    if (!open) return Promise.resolve();
    // The person can leave the document while its write is under way. The
    // status then belongs to the next one.
    const isStillOpen = () => target.read()?.document.id === open.document.id;
    const setStatus = (status: SaveStatus) => {
      if (isStillOpen()) statusStore.getState().setStatus(status);
    };
    const landed = () => {
      if (!isLastWrite()) setStatus("saving");
      else if (isStillOpen()) statusStore.getState().confirmSaved();
    };
    return put(open.document, open.revision).then(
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

  function persistNow(): Promise<void> {
    writes += 1;
    return queueWrite(writeOpen).finally(() => {
      writes -= 1;
    });
  }

  /**
   * The single debounced whole-document write. Edits to the open document
   * schedule this; it collapses a burst of edits into one IndexedDB put ~500ms
   * after the last change. Leading is off so the first keystroke doesn't write.
   */
  const controlled = F.makeControlledDebounce(
    () => {
      void persistNow();
    },
    { delay: 500, leading: false },
  );

  function isPending(): boolean {
    return controlled.isScheduled() || waiting;
  }

  /** Drops a pending write, when the open document is replaced or closed unsaved. */
  function cancel(): void {
    waiting = false;
    controlled.cancel();
  }

  /** Resolves once no write of the open document is queued or under way. */
  async function settled(): Promise<void> {
    await queue;
  }

  return {
    queueWrite,
    cancel,
    settled,

    setTarget(next: OpenPersistTarget<T>): void {
      target = next;
    },

    /** Holds the pending write back until `resume`, or a flush. */
    pause(): void {
      paused = true;
      if (!controlled.isScheduled()) return;
      controlled.cancel();
      waiting = true;
    },

    resume(): void {
      paused = false;
      if (!waiting) return;
      waiting = false;
      controlled.schedule();
    },

    schedule(): void {
      const { status, setStatus } = statusStore.getState();
      if (!A.includes(BLOCKED_STATUSES, status)) setStatus("saving");
      if (paused) waiting = true;
      else controlled.schedule();
    },

    /**
     * Flush a pending write immediately; called on a switch and on page-hide so
     * the worst-case loss window stays bounded to edits made after the last flush.
     */
    async flush(): Promise<void> {
      if (!isPending()) return;
      cancel();
      await persistNow();
    },

    /**
     * Writes what is not saved and waits for every write under way. A write
     * that failed is tried again. The save status then says whether the work
     * landed.
     */
    async settle(): Promise<void> {
      const failed = statusStore.getState().status === "failed";
      if (failed || isPending()) {
        cancel();
        await persistNow();
        return;
      }
      await settled();
    },
  };
}
