import {
  getLetter,
  listLetterIndex,
  type PutLetterError,
  revisionOf,
} from "@lanjut/resume/db";
import {
  cloneLetterAsNew,
  createLetter,
  type NewLetter,
} from "@lanjut/resume/letter/create-letter";
import {
  type CoverLetter,
  type LetterIndexEntry,
  letterIndexEntry,
} from "@lanjut/resume/letter/letter";
import { A, O, R, S } from "@mobily/ts-belt";
import { create } from "zustand";
import { isEditFrozen } from "../edit-lock";
import {
  dropStepsSince,
  mapHistory,
  NO_STEPS,
  recordEdit,
  redoStep,
  type UndoHistory,
  undoStep,
} from "../undo-history";
import { deleteLetterAnnounced, putLetterAnnounced } from "./announced-writes";
import { letterPersistence } from "./persistence";
import { upsertIndexEntry, withProfileId } from "./resume-store-index";
import type { OpenResult, OpenStatus } from "./resume-store-state";
import { useLetterSaveStatusStore } from "./save-status-store";

// The steps of the open letter, outside the reactive state as for the résumé.
// A letter has no tab, so its steps go when another letter opens.
let history: UndoHistory<CoverLetter> = NO_STEPS;

// The last letter asked for. A slower load of an earlier one must not win.
let openRequest = 0;

const SLOW_OPEN_MS = 300;

interface LetterStoreState {
  /** The library list, newest first. */
  index: ReadonlyArray<LetterIndexEntry>;
  indexStatus: "idle" | "loading" | "ready" | "error";
  /** Letters that failed migration. They are still on disk. */
  unreadableCount: number;
  open: CoverLetter | null;
  /** The stored revision that this window read or last wrote. */
  openRevision: number;
  openStatus: OpenStatus;
  /** Counts each undo and redo, for the inputs that own their value. */
  undoEpoch: number;
  canUndo: boolean;
  canRedo: boolean;

  hydrateIndex: () => Promise<void>;
  createLetter: (params: NewLetter) => Promise<CoverLetter>;
  /** False when the new name was not saved. The old one then stays. */
  renameLetter: (id: string, title: string) => Promise<boolean>;
  duplicateLetter: (
    id: string,
    title: string,
  ) => Promise<CoverLetter | undefined>;
  /** Deletes a letter, and returns it so that an undo can put it back. */
  removeLetter: (id: string) => Promise<CoverLetter | undefined>;
  restoreLetter: (letter: CoverLetter) => Promise<void>;
  /**
   * Writes letters from a backup as they are. Rejects when one does not land,
   * so a restore never reports a success that left a letter out.
   */
  importLetters: (letters: ReadonlyArray<CoverLetter>) => Promise<void>;
  /** Moves letters to another profile. The edit time stays. */
  moveToProfile: (
    ids: ReadonlyArray<string>,
    profileId: string,
  ) => Promise<void>;
  openLetter: (id: string) => Promise<OpenResult>;
  updateOpen: (update: (letter: CoverLetter) => CoverLetter) => void;
  /** Takes an edit back, and forgets the undo steps since `mark`. */
  takeBackOpen: (
    update: (letter: CoverLetter) => CoverLetter,
    mark: UndoHistory<CoverLetter>,
  ) => void;
  undo: () => void;
  redo: () => void;
  flush: () => Promise<void>;
}

function undoFlags() {
  return {
    canUndo: A.isNotEmpty(history.past),
    canRedo: A.isNotEmpty(history.future),
  };
}

/** The undo steps now, to come back to with `takeBackOpen`. */
export function markLetterHistory(): UndoHistory<CoverLetter> {
  return history;
}

export function resetLetterHistory(): void {
  history = NO_STEPS;
}

function stamped(letter: CoverLetter): CoverLetter {
  return { ...letter, updatedAt: new Date().toISOString() };
}

export const useLetterStore = create<LetterStoreState>()((set, get) => ({
  index: [],
  indexStatus: "idle",
  unreadableCount: 0,
  open: null,
  openRevision: 0,
  openStatus: "idle",
  undoEpoch: 0,
  canUndo: false,
  canRedo: false,

  async hydrateIndex() {
    set({ indexStatus: "loading" });
    try {
      const result = await listLetterIndex();
      set({
        index: result.entries,
        unreadableCount: result.unreadableCount,
        indexStatus: "ready",
      });
    } catch {
      set({ indexStatus: "error" });
    }
  },

  async createLetter(params) {
    const letter = createLetter({ ...params, title: S.trim(params.title) });
    await putLetterAnnounced(letter, "new");
    addToIndex(letter);
    return letter;
  },

  async renameLetter(id, title) {
    const named = S.trim(title);
    if (editableOpen(id)) return renameOpen(named);
    try {
      const source = await getLetter(id);
      if (!source) return false;
      const next = stamped({ ...source, title: named });
      const saved = await putLetterAnnounced(next, revisionOf(source));
      if (R.isError(saved)) return false;
      const written = R.getWithDefault(saved, next);
      addToIndex(written);
      if (get().open?.id === id) {
        set({ open: written, openRevision: revisionOf(written) });
      }
      return true;
    } catch {
      return false;
    }
  },

  async duplicateLetter(id, title) {
    const source = editableOpen(id) ?? (await getLetter(id));
    if (!source) return undefined;
    const copy = cloneLetterAsNew(source, title);
    await putLetterAnnounced(copy, "new");
    addToIndex(copy);
    return copy;
  },

  async removeLetter(id) {
    const removed = editableOpen(id) ?? (await getLetter(id));
    if (get().open?.id === id) releaseOpenLetter();
    // A write under way must land before the delete, or it brings it back.
    await letterPersistence.settled();
    dropFromIndex(id);
    await deleteLetterAnnounced(id);
    return removed;
  },

  async restoreLetter(letter) {
    const saved = await putLetterAnnounced(letter, "new");
    if (R.isOk(saved)) addToIndex(letter);
  },

  async importLetters(letters) {
    await letterPersistence.flush();
    const results = await letterPersistence.queueWrite(() =>
      Promise.all(
        A.map(letters, (letter) => putLetterAnnounced(letter, "replace")),
      ),
    );
    const written = A.filterMap(results, R.toOption);
    const reopened = A.find(written, (letter) => letter.id === get().open?.id);
    A.forEach(written, addToIndex);
    if (O.isSome(reopened)) {
      resetLetterHistory();
      set((state) => ({
        open: reopened,
        openRevision: revisionOf(reopened),
        undoEpoch: state.undoEpoch + 1,
        ...undoFlags(),
      }));
    }
    if (A.some(results, R.isError)) throw new Error("A letter was not saved.");
  },

  async moveToProfile(ids, profileId) {
    const move = withProfileId<CoverLetter>(ids, profileId);
    const results = await letterPersistence.queueWrite(() =>
      Promise.all(
        A.map(ids, async (id) => {
          const open = editableOpen(id);
          if (open) return putLetterAnnounced(move(open), get().openRevision);
          const stored = await getLetter(id);
          if (!stored)
            return R.makeError<CoverLetter, PutLetterError>("deleted");
          return putLetterAnnounced(move(stored), revisionOf(stored));
        }),
      ),
    );
    const written = A.filterMap(results, R.toOption);
    const movedIds = A.map(written, (item) => item.id);
    const moved = withProfileId<CoverLetter>(movedIds, profileId);
    const reopened = A.find(written, (letter) => letter.id === get().open?.id);
    // The snapshots follow, so an undo never carries it to the old profile.
    history = mapHistory(history, moved);
    set((state) => ({
      index: A.map(state.index, withProfileId(movedIds, profileId)),
      open: state.open ? moved(state.open) : state.open,
      openRevision: O.mapWithDefault(reopened, state.openRevision, revisionOf),
    }));
  },

  async openLetter(id) {
    openRequest += 1;
    const request = openRequest;
    if (get().open?.id === id) {
      set({ openStatus: "ready" });
      return "ready";
    }
    if (!(await settleOpenLetter())) return "blocked";
    if (request !== openRequest) return "superseded";
    const showLoading = () => {
      if (request === openRequest) set({ openStatus: "loading" });
    };
    if (get().openStatus === "missing") showLoading();
    const slow = setTimeout(showLoading, SLOW_OPEN_MS);
    const letter = await getLetter(id).catch(() => undefined);
    clearTimeout(slow);
    if (request !== openRequest) return "superseded";
    // An edit can land while the next letter loads.
    if (!(await settleOpenLetter())) {
      set({ openStatus: "ready" });
      return "blocked";
    }
    if (request !== openRequest) return "superseded";
    resetLetterHistory();
    if (!letter) {
      set({ open: null, openStatus: "missing", ...undoFlags() });
      return "missing";
    }
    set({
      open: letter,
      openRevision: revisionOf(letter),
      openStatus: "ready",
      ...undoFlags(),
    });
    addToIndex(letter);
    useLetterSaveStatusStore.getState().setStatus("saved");
    return "ready";
  },

  updateOpen(update) {
    const current = editable();
    if (!current) return;
    const updated = update(current);
    if (updated === current) return;
    history = recordEdit(history, current, Date.now());
    showOpen(stamped(updated));
  },

  takeBackOpen(update, mark) {
    const current = editable();
    if (!current) return;
    const updated = update(current);
    history = dropStepsSince(history, mark);
    if (updated === current) set(undoFlags());
    else showOpen(stamped(updated));
  },

  undo() {
    rewind(undoStep);
  },

  redo() {
    rewind(redoStep);
  },

  flush() {
    return letterPersistence.flush();
  },
}));

function addToIndex(letter: CoverLetter): void {
  useLetterStore.setState((state) => ({
    index: upsertIndexEntry(state.index, letterIndexEntry(letter)),
  }));
}

function dropFromIndex(id: string): void {
  useLetterStore.setState((state) => ({
    index: A.reject(state.index, (item) => item.id === id),
  }));
}

/** The open letter, when this window edits it. */
function editable(): CoverLetter | null {
  const open = useLetterStore.getState().open;
  return open && !isEditFrozen("letter", open.id) ? open : null;
}

function editableOpen(id: string): CoverLetter | null {
  const open = editable();
  return open?.id === id ? open : null;
}

/** Shows the next state of the open letter, and saves it in a moment. */
function showOpen(letter: CoverLetter): void {
  useLetterStore.setState({ open: letter, ...undoFlags() });
  addToIndex(letter);
  letterPersistence.schedule();
}

function rewind(step: typeof undoStep<CoverLetter>): void {
  const current = editable();
  if (!current) return;
  const taken = step(history, current);
  if (O.isNone(taken)) return;
  history = taken.history;
  useLetterStore.setState((state) => ({ undoEpoch: state.undoEpoch + 1 }));
  showOpen(stamped(taken.document));
}

/** Renames the open letter and saves it. A name that does not land goes back. */
async function renameOpen(title: string): Promise<boolean> {
  const store = useLetterStore.getState();
  const { status, setStatus } = useLetterSaveStatusStore.getState();
  const before = store.open;
  const steps = history;
  store.updateOpen((letter) => ({ ...letter, title }));
  const renamed = useLetterStore.getState().open;
  await letterPersistence.flush();
  const after = useLetterSaveStatusStore.getState().status;
  const open = useLetterStore.getState().open;
  if (!before || !open || open.id !== before.id) return true;
  if (after === "saved" || after === "saving") return true;
  // An edit made since then stays, with the old name.
  if (open === renamed) history = steps;
  const kept = open === renamed ? before : { ...open, title: before.title };
  useLetterStore.setState({ open: kept, ...undoFlags() });
  addToIndex(kept);
  // Nothing is unsaved once the name is back.
  if (open === renamed && status === "saved" && after === "failed") {
    setStatus("saved");
  }
  return false;
}

/** Saves the open letter. False when that save does not land. */
async function settleOpenLetter(): Promise<boolean> {
  if (!useLetterStore.getState().open) return true;
  await letterPersistence.settle();
  return useLetterSaveStatusStore.getState().status === "saved";
}

/** Lets the open letter and its undo steps go, and what it has not saved. */
export function releaseOpenLetter(): void {
  letterPersistence.cancel();
  resetLetterHistory();
  useLetterStore.setState({
    open: null,
    openRevision: 0,
    openStatus: "idle",
    ...undoFlags(),
  });
  useLetterSaveStatusStore.getState().setStatus("saved");
}

letterPersistence.setTarget({
  read() {
    const { open, openRevision } = useLetterStore.getState();
    return open ? { document: open, revision: openRevision } : null;
  },
  wrote(written) {
    if (useLetterStore.getState().open?.id !== written.id) return;
    useLetterStore.setState({ openRevision: revisionOf(written) });
  },
});
