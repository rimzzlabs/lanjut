import {
  cloneResumeAsNew,
  convertCustomSection,
  createCustomSection,
  isReorderableSection,
  presetSectionIndex,
  type Resume,
  updateSectionById,
  updateSections,
} from "@lanjut/resume";
import {
  getActiveProfileId,
  getResume,
  listResumeIndex,
  type PutResumeError,
  putLeftovers,
  revisionOf,
  setLastOpenedResumeId,
} from "@lanjut/resume/db";
import { A, O, pipe, R, S } from "@mobily/ts-belt";
import { create } from "zustand";
import { isEditFrozen } from "../edit-lock";
import { keepTabs } from "../resume-tabs";
import {
  dropStepsSince,
  EMPTY_HISTORY,
  followBackgroundMove,
  forgetHistory,
  historyFor,
  mapHistory,
  type ParkedHistories,
  parkHistory,
  recordBackgroundEdit,
  recordEdit,
  redoStep,
  type UndoHistory,
  undoStep,
} from "../undo-history";
import { deleteResumeAnnounced, putResumeAnnounced } from "./announced-writes";
import { useLetterStore } from "./letter-store";
import { buildNewResume } from "./new-resume";
import {
  cancelOpenResumePersist,
  flushOpenResumePersist,
  queueOpenWrite,
  scheduleOpenResumePersist,
  setOpenPersistTarget,
  settleOpenResumePersist,
} from "./persistence";
import { syncIndexEntry, withProfileId } from "./resume-store-index";
import type { ResumeStoreState } from "./resume-store-state";
import { useResumeTabsStore } from "./resume-tabs-store";
import { useSaveStatusStore } from "./save-status-store";

// The history of the open document, and those of the résumés in background
// tabs. Kept at module level so a new step does not re-render subscribers;
// `canUndo` and `canRedo` mirror the open one into reactive state.
let undoHistory: UndoHistory = EMPTY_HISTORY;
let parkedHistories: ParkedHistories = {};

/** The undo steps now, to come back to with `takeBackOpen`. */
export function markUndoHistory(): UndoHistory {
  return undoHistory;
}

export function resetUndoHistory(): void {
  undoHistory = EMPTY_HISTORY;
}

/** Drops the history of a résumé in a background tab, when that tab closes. */
export function forgetParkedHistory(id: string): void {
  parkedHistories = forgetHistory(parkedHistories, id);
}

function undoFlags(history: UndoHistory) {
  return {
    canUndo: A.isNotEmpty(history.past),
    canRedo: A.isNotEmpty(history.future),
  };
}

// The last résumé asked for. A slower load of an earlier one must not win.
let openRequest = 0;

// A load from this device takes a few milliseconds. Up to this limit the
// résumé before it stays on screen, and nothing flashes.
const SLOW_OPEN_MS = 300;

export const useResumeStore = create<ResumeStoreState>()((set, get) => ({
  index: [],
  indexStatus: "idle",
  unreadableCount: 0,
  open: null,
  openRevision: 0,
  openStatus: "idle",
  leftoversVersion: 0,
  undoEpoch: 0,
  canUndo: false,
  canRedo: false,

  async hydrateIndex() {
    set({ indexStatus: "loading" });
    try {
      const result = await listResumeIndex();
      set({
        index: result.entries,
        unreadableCount: result.unreadableCount,
        indexStatus: "ready",
      });
      const saved = A.map(result.entries, (entry) => entry.id);
      const openId = get().open?.id;
      const existing = openId ? A.append(saved, openId) : saved;
      useResumeTabsStore.getState().change((ids) => keepTabs(ids, existing));
    } catch {
      set({ indexStatus: "error" });
    }
  },

  async createResume(title, options) {
    // A résumé made without a profile (the landing page) joins the active one.
    const profileId =
      options?.profile?.id ?? (await getActiveProfileId()) ?? undefined;
    const resume = {
      ...buildNewResume(S.trim(title), options),
      profileId,
    };
    await putResumeAnnounced(resume, "new");
    if (options?.source === "import" && options.imported) {
      await putLeftovers(resume.id, options.imported.leftovers);
      set((state) => ({ leftoversVersion: state.leftoversVersion + 1 }));
    }
    set((state) => ({ index: syncIndexEntry(state.index, resume) }));
    return resume;
  },

  async renameResume(id, title) {
    if (editableOpen(id)) return renameOpen(S.trim(title));
    try {
      const source = await getResume(id);
      if (!source) return false;
      const next: Resume = {
        ...source,
        title: S.trim(title),
        updatedAt: new Date().toISOString(),
      };
      const saved = await putResumeAnnounced(next, revisionOf(source));
      if (R.isError(saved)) return false;
      const written = R.getWithDefault(saved, next);
      parkedHistories = recordBackgroundEdit(parkedHistories, {
        before: source,
        written,
      });
      // A frozen copy on screen takes the stored document, with its new name.
      const frozen = get().open?.id === id && !editableOpen(id);
      set((state) => ({
        index: syncIndexEntry(state.index, next),
        ...(frozen && { open: written, openRevision: revisionOf(written) }),
      }));
      return true;
    } catch {
      return false;
    }
  },

  async duplicateResume(id, title) {
    const source = editableOpen(id) ?? (await getResume(id));
    if (!source) return undefined;
    const copy = cloneResumeAsNew(source, title);
    await putResumeAnnounced(copy, "new");
    set((state) => ({ index: syncIndexEntry(state.index, copy) }));
    return copy;
  },

  async removeResume(id) {
    const current = get().open;
    const resume = editableOpen(id) ?? (await getResume(id));
    const letter = await useLetterStore.getState().releaseLettersOf(id);
    if (current?.id === id) resetUndoHistory();
    forgetParkedHistory(id);
    useResumeTabsStore.getState().close(id);
    set((state) => {
      const isOpen = state.open?.id === id;
      return {
        index: A.reject(state.index, (item) => item.id === id),
        open: isOpen ? null : state.open,
        openStatus: isOpen ? "idle" : state.openStatus,
        canUndo: isOpen ? false : state.canUndo,
        canRedo: isOpen ? false : state.canRedo,
      };
    });
    if (current?.id === id) {
      cancelOpenResumePersist();
      useSaveStatusStore.getState().setStatus("saved");
    }
    const stored = await deleteResumeAnnounced(id);
    if (!resume) return undefined;
    // The open letter can hold an edit that was not saved.
    const letters = A.map(stored, (item) =>
      letter?.id === item.id ? letter : item,
    );
    return { resume, letters };
  },

  async restoreResume(removed) {
    const { resume, letters } = removed;
    const saved = await putResumeAnnounced(resume, "new");
    if (R.isError(saved)) return;
    set((state) => ({ index: syncIndexEntry(state.index, resume) }));
    await useLetterStore.getState().restoreLetters(letters);
  },

  async importResumes(resumes) {
    await flushOpenResumePersist();
    const results = await queueOpenWrite(() =>
      Promise.all(
        A.map(resumes, (resume) => putResumeAnnounced(resume, "replace")),
      ),
    );
    const written = A.filterMap(results, R.toOption);
    const reopened = A.find(written, (resume) => resume.id === get().open?.id);
    if (O.isSome(reopened)) resetUndoHistory();
    set((state) => ({
      index: A.reduce(written, state.index, syncIndexEntry),
      ...(O.isSome(reopened) && {
        open: reopened,
        openRevision: revisionOf(reopened),
        canUndo: false,
        canRedo: false,
      }),
    }));
  },

  async moveToProfile(ids, profileId) {
    const move = withProfileId<Resume>(ids, profileId);
    const results = await queueOpenWrite(() =>
      Promise.all(
        A.map(ids, async (id) => {
          const open = editableOpen(id);
          if (open) return putResumeAnnounced(move(open), get().openRevision);
          const before = await getResume(id);
          if (!before) return R.makeError<Resume, PutResumeError>("deleted");
          const saved = await putResumeAnnounced(
            move(before),
            revisionOf(before),
          );
          R.tap(saved, (written) => {
            parkedHistories = followBackgroundMove(parkedHistories, {
              before,
              written,
            });
          });
          return saved;
        }),
      ),
    );
    const written = A.filterMap(results, R.toOption);
    const movedIds = A.map(written, (item) => item.id);
    const moved = withProfileId<Resume>(movedIds, profileId);
    const reopened = A.find(written, (resume) => resume.id === get().open?.id);
    // Undo snapshots of the open document follow it, so a rewind never
    // carries it back to the old profile.
    undoHistory = mapHistory(undoHistory, moved);
    set((state) => ({
      index: A.map(state.index, withProfileId(movedIds, profileId)),
      open: state.open ? moved(state.open) : state.open,
      openRevision: O.mapWithDefault(reopened, state.openRevision, revisionOf),
    }));
  },

  async openResume(id) {
    const tabs = useResumeTabsStore.getState();
    openRequest += 1;
    const request = openRequest;
    if (get().open?.id === id) {
      tabs.open(id);
      set({ openStatus: "ready" });
      return "ready";
    }
    if (!(await settleOpenDocument())) return "blocked";
    if (request !== openRequest) return "superseded";
    const showLoading = () => {
      if (request === openRequest) set({ openStatus: "loading" });
    };
    // A missing résumé leaves nothing on screen to keep.
    if (get().openStatus === "missing") showLoading();
    const slow = setTimeout(showLoading, SLOW_OPEN_MS);
    // A document that fails migration reads as missing rather than leaving the
    // editor stuck on "loading"; the raw document stays untouched on disk.
    const resume = await getResume(id).catch(() => undefined);
    clearTimeout(slow);
    if (request !== openRequest) return "superseded";
    // An edit can land while the next résumé loads.
    if (!(await settleOpenDocument())) {
      set({ openStatus: "ready" });
      return "blocked";
    }
    if (request !== openRequest) return "superseded";
    parkOpenHistory();
    if (!resume) {
      set({
        open: null,
        openStatus: "missing",
        canUndo: false,
        canRedo: false,
      });
      return "missing";
    }
    undoHistory = historyFor(parkedHistories, id, revisionOf(resume));
    forgetParkedHistory(id);
    set((state) => ({
      open: resume,
      openRevision: revisionOf(resume),
      openStatus: "ready",
      index: syncIndexEntry(state.index, resume),
      ...undoFlags(undoHistory),
    }));
    tabs.open(id);
    useSaveStatusStore.getState().setStatus("saved");
    await setLastOpenedResumeId(id);
    return "ready";
  },

  updateOpen(update) {
    const current = get().open;
    if (!current || isEditFrozen("resume", current.id)) return;
    const updated = update(current);
    if (updated === current) return;
    const next = { ...updated, updatedAt: new Date().toISOString() };
    undoHistory = recordEdit(undoHistory, current, Date.now());
    set((state) => ({
      open: next,
      index: syncIndexEntry(state.index, next),
      ...undoFlags(undoHistory),
    }));
    scheduleOpenResumePersist();
  },

  takeBackOpen(update, mark) {
    const current = get().open;
    if (!current || isEditFrozen("resume", current.id)) return;
    const updated = update(current);
    undoHistory = dropStepsSince(undoHistory, mark);
    if (updated === current) {
      set(undoFlags(undoHistory));
      return;
    }
    const next = { ...updated, updatedAt: new Date().toISOString() };
    set((state) => ({
      open: next,
      index: syncIndexEntry(state.index, next),
      ...undoFlags(undoHistory),
    }));
    scheduleOpenResumePersist();
  },

  undo() {
    rewindOpen(undoStep);
  },

  redo() {
    rewindOpen(redoStep);
  },

  reorderSections(from, to) {
    get().updateOpen((resume) => {
      // Indices address the reorderable subset; map them onto absolute positions
      // in `sections` so pinned sections (Summary) keep their slots untouched.
      const sections = resume.sections;
      const slots = A.reduceWithIndex(
        sections,
        [] as ReadonlyArray<number>,
        (acc, section, index) =>
          isReorderableSection(section.type) ? A.append(acc, index) : acc,
      );
      if (
        from < 0 ||
        to < 0 ||
        from >= A.length(slots) ||
        to >= A.length(slots) ||
        from === to
      ) {
        return resume;
      }
      const moving = pipe(
        A.get(slots, from),
        O.flatMap((slot) => A.get(sections, slot)),
      );
      if (O.isNone(moving)) return resume;
      const reordered = pipe(
        slots,
        A.filterMap((slot) => A.get(sections, slot)),
        A.removeAt(from),
        A.insertAt(to, moving),
      );
      return updateSections(
        resume,
        A.mapWithIndex((index, section) =>
          pipe(
            A.getIndexBy(slots, (slot) => slot === index),
            O.flatMap((position) => A.get(reordered, position)),
            O.getWithDefault(section),
          ),
        ),
      );
    });
  },

  applySectionOrder(preset) {
    // Stable sort by the preset's index; unknown types keep their relative
    // order at the end. Pinned sections already sort to their fixed slots.
    get().updateOpen((resume) =>
      updateSections(
        resume,
        A.sort(
          (a, b) =>
            presetSectionIndex(preset, a.type) -
            presetSectionIndex(preset, b.type),
        ),
      ),
    );
  },

  addCustomSection(title) {
    const section = createCustomSection("rich", title);
    get().updateOpen((resume) => updateSections(resume, A.append(section)));
    return section.id;
  },

  renameCustomSection(id, title) {
    get().updateOpen((resume) =>
      updateSections(
        resume,
        updateSectionById(id, (section) => {
          if (section.type !== "custom") return section;
          return { ...section, title };
        }),
      ),
    );
  },

  removeCustomSection(id) {
    get().updateOpen((resume) =>
      updateSections(
        resume,
        A.reject((section) => section.id === id && section.type === "custom"),
      ),
    );
  },

  setCustomVariant(id, variant) {
    get().updateOpen((resume) =>
      updateSections(
        resume,
        updateSectionById(id, (section) => {
          if (section.type !== "custom") return section;
          return convertCustomSection(section, variant);
        }),
      ),
    );
  },

  toggleSectionVisibility(id) {
    get().updateOpen((resume) =>
      updateSections(
        resume,
        updateSectionById(id, (section) => ({
          ...section,
          hidden: !section.hidden,
        })),
      ),
    );
  },

  replaceOpenWithImport(imported) {
    const current = get().open;
    if (!current) return;
    get().updateOpen((resume) => ({
      ...resume,
      header: imported.resume.header,
      sections: imported.resume.sections,
    }));
    void putLeftovers(current.id, imported.leftovers);
    set((state) => ({ leftoversVersion: state.leftoversVersion + 1 }));
  },

  flush() {
    return flushOpenResumePersist();
  },
}));

/** The open document when it is `id` and this window edits it, not a frozen copy. */
function editableOpen(id: string): Resume | null {
  const open = useResumeStore.getState().open;
  if (open?.id !== id || isEditFrozen("resume", id)) return null;
  return open;
}

/** Renames the open document and saves it. A name that does not land goes away again. */
async function renameOpen(title: string): Promise<boolean> {
  const { getState, setState } = useResumeStore;
  const { status, setStatus } = useSaveStatusStore.getState();
  const before = getState().open;
  const history = undoHistory;
  getState().updateOpen((resume) => ({ ...resume, title }));
  const renamed = getState().open;
  await flushOpenResumePersist();
  const after = useSaveStatusStore.getState().status;
  const open = getState().open;
  if (!before || !open || open.id !== before.id) return true;
  if (after === "saved" || after === "saving") return true;

  // An edit made since then stays, with the old name.
  const kept = open === renamed ? before : { ...open, title: before.title };
  if (open === renamed) undoHistory = history;
  setState((state) => ({
    open: kept,
    index: syncIndexEntry(state.index, kept),
    ...undoFlags(undoHistory),
  }));
  if (open === renamed && status === "saved" && after === "failed") {
    setStatus("saved");
  }
  return false;
}

/** Saves the open document. False when that save does not land. */
async function settleOpenDocument(): Promise<boolean> {
  if (!useResumeStore.getState().open) return true;
  await settleOpenResumePersist();
  return useSaveStatusStore.getState().status === "saved";
}

/**
 * Keeps the undo steps of the open document for the return to its tab. When
 * that tab closed, the steps go with it.
 */
function parkOpenHistory(): void {
  const { open, openRevision } = useResumeStore.getState();
  if (open && A.includes(useResumeTabsStore.getState().ids, open.id)) {
    parkedHistories = parkHistory(parkedHistories, open.id, {
      history: undoHistory,
      revision: openRevision,
    });
  }
  resetUndoHistory();
}

/** Moves the open document one step along its history. */
function rewindOpen(step: typeof undoStep<Resume>): void {
  const current = useResumeStore.getState().open;
  if (!current || isEditFrozen("resume", current.id)) return;
  const taken = step(undoHistory, current);
  if (O.isNone(taken)) return;
  undoHistory = taken.history;
  const restored = { ...taken.document, updatedAt: new Date().toISOString() };
  useResumeStore.setState((state) => ({
    open: restored,
    index: syncIndexEntry(state.index, restored),
    undoEpoch: state.undoEpoch + 1,
    ...undoFlags(undoHistory),
  }));
  scheduleOpenResumePersist();
}

function readOpenCopy() {
  const state = useResumeStore.getState();
  if (!state.open) return null;
  return { document: state.open, revision: state.openRevision };
}

function recordWrite(written: Resume): void {
  if (useResumeStore.getState().open?.id !== written.id) return;
  useResumeStore.setState({ openRevision: revisionOf(written) });
}

setOpenPersistTarget({ read: readOpenCopy, wrote: recordWrite });
