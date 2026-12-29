import type { Resume } from "@lanjut/resume";
import { revisionOf } from "@lanjut/resume/db/revision";
import { A, D, O, pipe } from "@mobily/ts-belt";

const UNDO_LIMIT = 100;
/**
 * Edits landing within this window join the previous undo step. Form writes
 * arrive once per keystroke and slider drags once per tick, so without
 * coalescing a single word would cost a dozen undo presses.
 */
const UNDO_GROUP_MS = 600;

/**
 * The undo and redo steps of one document, a résumé or a cover letter. A step
 * holds an earlier document by reference: updates are pure, so a snapshot never
 * changes after it is taken.
 */
export interface UndoHistory<T = Resume> {
  past: ReadonlyArray<T>;
  future: ReadonlyArray<T>;
  groupUntil: number;
}

/** No steps, for a document of any kind. */
export const NO_STEPS: UndoHistory<never> = {
  past: [],
  future: [],
  groupUntil: 0,
};

export const EMPTY_HISTORY: UndoHistory = NO_STEPS;

/** Records an edit of `current`, which joins the last step inside the window. */
export function recordEdit<T>(
  history: UndoHistory<T>,
  current: T,
  now: number,
): UndoHistory<T> {
  const past =
    now > history.groupUntil
      ? A.sliceToEnd(A.append(history.past, current), -UNDO_LIMIT)
      : history.past;
  return { past, future: [], groupUntil: now + UNDO_GROUP_MS };
}

/**
 * Forgets the steps recorded since `mark`, for an edit that was taken back. A
 * mark that an undo went behind has no such steps left, only ones to redo.
 */
export function dropStepsSince<T extends object>(
  history: UndoHistory<T>,
  mark: UndoHistory<T>,
): UndoHistory<T> {
  if (history === mark) return history;
  const past = O.mapWithDefault(A.last(mark.past), [], (last) =>
    O.mapWithDefault(
      A.getIndexBy(history.past, (step) => step === last),
      history.past,
      (index) => A.slice(history.past, 0, index + 1),
    ),
  );
  return { past, future: [], groupUntil: 0 };
}

interface HistoryStep<T> {
  document: T;
  history: UndoHistory<T>;
}

export function undoStep<T extends object>(
  history: UndoHistory<T>,
  current: T,
): O.Option<HistoryStep<T>> {
  return O.map(A.last(history.past), (document) => ({
    document,
    history: {
      past: A.initOrEmpty(history.past),
      future: A.append(history.future, current),
      groupUntil: 0,
    },
  }));
}

export function redoStep<T extends object>(
  history: UndoHistory<T>,
  current: T,
): O.Option<HistoryStep<T>> {
  return O.map(A.last(history.future), (document) => ({
    document,
    history: {
      past: A.append(history.past, current),
      future: A.initOrEmpty(history.future),
      groupUntil: 0,
    },
  }));
}

export function mapHistory<T>(
  history: UndoHistory<T>,
  change: (document: T) => T,
): UndoHistory<T> {
  return {
    ...history,
    past: A.map(history.past, change),
    future: A.map(history.future, change),
  };
}

/** The history of a résumé in a background tab, at the revision it was left on. */
interface ParkedHistory {
  history: UndoHistory;
  revision: number;
}

/** By résumé id. */
export type ParkedHistories = Readonly<Record<string, ParkedHistory>>;

export function forgetHistory(
  parked: ParkedHistories,
  id: string,
): ParkedHistories {
  return D.deleteKey(parked, id);
}

export function parkHistory(
  parked: ParkedHistories,
  id: string,
  entry: ParkedHistory,
): ParkedHistories {
  const { past, future } = entry.history;
  if (A.isEmpty(past) && A.isEmpty(future)) return forgetHistory(parked, id);
  return D.set(parked, id, {
    ...entry,
    history: { ...entry.history, groupUntil: 0 },
  });
}

/**
 * The history to go on with when the résumé opens again. Another revision
 * means another window wrote it, and its steps no longer lead to what is
 * stored, so the history starts empty.
 */
export function historyFor(
  parked: ParkedHistories,
  id: string,
  revision: number,
): UndoHistory {
  return pipe(
    D.get(parked, id),
    O.filter((entry) => entry.revision === revision),
    O.mapWithDefault(EMPTY_HISTORY, (entry) => entry.history),
  );
}

/** What this window wrote to a résumé that it does not have open. */
interface BackgroundWrite {
  before: Resume;
  written: Resume;
}

function followWrite(
  parked: ParkedHistories,
  write: BackgroundWrite,
  change: (history: UndoHistory) => UndoHistory,
): ParkedHistories {
  const { before, written } = write;
  return pipe(
    D.get(parked, written.id),
    O.filter((entry) => entry.revision === revisionOf(before)),
    O.mapWithDefault(parked, (entry) =>
      D.set(parked, written.id, {
        history: change(entry.history),
        revision: revisionOf(written),
      }),
    ),
  );
}

/** A rename from a list is one more undo step, as it is for the open résumé. */
export function recordBackgroundEdit(
  parked: ParkedHistories,
  write: BackgroundWrite,
): ParkedHistories {
  return followWrite(parked, write, (history) => ({
    ...recordEdit({ ...history, groupUntil: 0 }, write.before, 1),
    groupUntil: 0,
  }));
}

/**
 * A move to another profile is not an undo step. The snapshots follow the
 * résumé, so an undo never carries it back to the old profile.
 */
export function followBackgroundMove(
  parked: ParkedHistories,
  write: BackgroundWrite,
): ParkedHistories {
  const profileId = write.written.profileId;
  return followWrite(parked, write, (history) =>
    mapHistory(history, (resume) => ({ ...resume, profileId })),
  );
}
