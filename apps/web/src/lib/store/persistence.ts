import { putLetterAnnounced, putResumeAnnounced } from "./announced-writes";
import { createOpenPersistence } from "./open-persistence";
import {
  useLetterSaveStatusStore,
  useSaveStatusStore,
} from "./save-status-store";

/** Saves the open résumé. */
export const {
  queueWrite: queueOpenWrite,
  setTarget: setOpenPersistTarget,
  schedule: scheduleOpenResumePersist,
  cancel: cancelOpenResumePersist,
  flush: flushOpenResumePersist,
  settle: settleOpenResumePersist,
  settled: openWritesSettled,
  pause: pauseOpenResumePersist,
  resume: resumeOpenResumePersist,
} = createOpenPersistence({
  put: putResumeAnnounced,
  statusStore: useSaveStatusStore,
});

/** Saves the open cover letter. */
export const letterPersistence = createOpenPersistence({
  put: putLetterAnnounced,
  statusStore: useLetterSaveStatusStore,
});

/** Writes every pending edit now, such as before a page change. */
export async function flushOpenDocuments(): Promise<void> {
  await Promise.all([flushOpenResumePersist(), letterPersistence.flush()]);
}

/**
 * Register the page-lifecycle flush safety net. Returns a cleanup. Intended to be
 * called once from a client provider effect; synchronizing with the browser's
 * lifecycle is a legitimate external-system effect.
 */
export function registerFlushListeners(): () => void {
  const onVisibilityChange = () => {
    if (document.visibilityState === "hidden") void flushOpenDocuments();
  };
  const onPageHide = () => {
    void flushOpenDocuments();
  };

  window.addEventListener("visibilitychange", onVisibilityChange);
  window.addEventListener("pagehide", onPageHide);

  return () => {
    window.removeEventListener("visibilitychange", onVisibilityChange);
    window.removeEventListener("pagehide", onPageHide);
  };
}
