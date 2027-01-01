import type {
  CustomVariant,
  Resume,
  ResumeIndexEntry,
  SectionOrderPreset,
} from "@lanjut/resume";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import type { UndoHistory } from "../undo-history";
import type { CreateResumeOptions } from "./new-resume";

type IndexStatus = "idle" | "loading" | "ready" | "error";
/**
 * Where the last `openResume` stands. The document before it stays open while
 * the next one loads, and `loading` is set only when that load is slow.
 */
export type OpenStatus = "idle" | "loading" | "ready" | "missing";

/**
 * `blocked`: the document before it could not be saved, so it stays open.
 * `superseded`: another résumé was asked for while this one loaded.
 */
export type OpenResult = "ready" | "missing" | "blocked" | "superseded";

/** What a delete took away, so that an undo can put it all back. */
export interface RemovedResume {
  resume: Resume;
  letters: ReadonlyArray<CoverLetter>;
}

export interface ResumeStoreState {
  /** The lightweight Library list, newest first. Not the full document bodies. */
  index: readonly ResumeIndexEntry[];
  indexStatus: IndexStatus;
  /** Documents that failed migration (see ResumeIndexResult). Still on disk. */
  unreadableCount: number;
  /** The single fully-hydrated open document, or null when none is open. */
  open: Resume | null;
  /**
   * The stored revision of the open document that this window read or last
   * wrote. Every write of it expects this number, so a save never lands over
   * another window's.
   */
  openRevision: number;
  openStatus: OpenStatus;
  /** Bumped whenever a document's import leftovers change, so views re-read them. */
  leftoversVersion: number;
  /**
   * Bumped on every undo and redo. The section forms own their values (RHF
   * writes into the store, never the reverse), so a rewind only reaches a
   * mounted form by remounting it: the accordion keys on this counter the same
   * way it already keys on the open document's id.
   */
  undoEpoch: number;
  canUndo: boolean;
  canRedo: boolean;

  hydrateIndex: () => Promise<void>;
  createResume: (
    title: string,
    options?: CreateResumeOptions,
  ) => Promise<Resume>;
  /** False when the new name was not saved. The old one then stays. */
  renameResume: (id: string, title: string) => Promise<boolean>;
  duplicateResume: (id: string, title: string) => Promise<Resume | undefined>;
  /** Delete a résumé and its cover letters; returns them all for an undo. */
  removeResume: (id: string) => Promise<RemovedResume | undefined>;
  /** Write a removed résumé back, and then its letters (undo). */
  restoreResume: (removed: RemovedResume) => Promise<void>;
  /**
   * Write imported documents as they are (ids and edit times included) and
   * add them to the index. A pending save of the open document lands first,
   * and an open document the import replaces reloads, so neither overwrites
   * the other.
   */
  importResumes: (resumes: ReadonlyArray<Resume>) => Promise<void>;
  /**
   * Move résumés to another profile. Organization only: the edit time stays,
   * so the library order does not change.
   */
  moveToProfile: (
    ids: ReadonlyArray<string>,
    profileId: string,
  ) => Promise<void>;
  /**
   * Open a résumé in its tab. The open document is saved first, and stays open
   * when that save does not land.
   */
  openResume: (id: string) => Promise<OpenResult>;
  /** Apply an edit to the open document; schedules a debounced persist. */
  updateOpen: (update: (resume: Resume) => Resume) => void;
  /** Rewind the open document one undo step; no-op when the history is empty. */
  /**
   * Takes an edit back: applies `update` with no step of its own, and forgets
   * the steps since `mark` (`markUndoHistory`).
   */
  takeBackOpen: (update: (resume: Resume) => Resume, mark: UndoHistory) => void;
  undo: () => void;
  /** Reapply the last undone step; no-op when nothing was undone. */
  redo: () => void;
  /**
   * Move a reorderable section from one position to another. Indices are into the
   * reorderable subset (Summary and the Header are pinned and excluded); pinned
   * sections keep their slots.
   */
  reorderSections: (from: number, to: number) => void;
  /** Restore sections to the canonical reading order (the default). */
  applySectionOrder: (preset: SectionOrderPreset) => void;
  /** Append a new custom section (rich variant) with the given title; returns its id. */
  addCustomSection: (title: string) => string;
  /** Rename a custom section by id; no-op for a core or missing section. */
  renameCustomSection: (id: string, title: string) => void;
  /** Remove a custom section by id; no-op for a core or missing section. */
  removeCustomSection: (id: string) => void;
  /** Switch a custom section's variant, converting its content across. */
  setCustomVariant: (id: string, variant: CustomVariant) => void;
  /**
   * Toggle a section's presentation-only visibility. Hidden sections keep
   * their content and slot in the list; they are only omitted from the
   * preview and exports.
   */
  toggleSectionVisibility: (id: string) => void;
  /**
   * Overwrite the open document's content (header + sections) with a parsed PDF
   * import, keeping its id, title, template, and language, and store the import's
   * leftovers against it. For importing into an existing document in place.
   */
  replaceOpenWithImport: (imported: {
    resume: Resume;
    leftovers: string[];
  }) => void;
  /** Force any pending write to commit now (e.g. before navigating away). */
  flush: () => Promise<void>;
}
