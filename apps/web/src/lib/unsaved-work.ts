import type { SaveStatus } from "./store/save-status-store";

/** Where the open résumé stands when the person wants to leave it. */
export interface OpenWork {
  status: SaveStatus;
  /** The code holds a text that never reached the résumé. */
  unappliedCode: boolean;
  /** The editor shows the résumé, so the conflict dialog can speak. */
  shown: boolean;
}

/**
 * - `go`: everything is saved.
 * - `ask`: the person decides what happens to the unsaved work.
 * - `conflict`: the conflict dialog is on screen and already asks.
 */
export type LeaveStep = "go" | "ask" | "conflict";

export function leaveStep(work: OpenWork): LeaveStep {
  const conflict = work.status === "changed" || work.status === "deleted";
  if (conflict && work.shown) return "conflict";
  if (work.status === "saved" && !work.unappliedCode) return "go";
  return "ask";
}

/** Why the work is not saved. It picks the words of the dialog. */
export type UnsavedReason = Exclude<SaveStatus, "saved"> | "code";

/** The reason, or null once everything is saved. */
export function unsavedReason(work: OpenWork): UnsavedReason | null {
  if (work.status === "saved") return work.unappliedCode ? "code" : null;
  if (work.status === "saving" && work.unappliedCode) return "code";
  return work.status;
}

/** Whether another save can land. If not, the dialog does not offer one. */
export function canSaveWork(work: OpenWork): boolean {
  if (work.unappliedCode) return false;
  return work.status === "saving" || work.status === "failed";
}
