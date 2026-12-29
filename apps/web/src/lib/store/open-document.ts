import type { StoreApi } from "zustand";
import type { PageDocument } from "../page-document";
import type { PageTextEdit } from "./page-text-store";
import type { OpenStatus } from "./resume-store-state";

/** The part of the résumé store and of the letter store that the editor reads. */
export interface OpenDocumentState {
  open: PageDocument | null;
  openStatus: OpenStatus;
  undoEpoch: number;
  canUndo: boolean;
  canRedo: boolean;
  undo: () => void;
  redo: () => void;
}

/** A change that both kinds of document take. */
export type DocumentChange = <T extends PageDocument>(document: T) => T;

/** The one open document that a part of the editor reads and writes. */
export interface OpenDocument {
  kind: "resume" | "letter";
  store: Pick<
    StoreApi<OpenDocumentState>,
    "getState" | "getInitialState" | "subscribe"
  >;
  update: (change: DocumentChange) => void;
  /** Writes an edit made on the page. False when the document did not take it. */
  writeText: (edit: PageTextEdit) => boolean;
  /**
   * Starts a visit to a text. The function it returns puts a value back and
   * forgets the undo steps of the visit.
   */
  startVisit: () => (edit: PageTextEdit) => boolean;
}
