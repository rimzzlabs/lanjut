import type { DocumentRef } from "./routes";
import type { OpenStatus } from "./store/resume-store-state";

/**
 * What the editor shows for the document that its address names.
 * - `ready`: that document, open for editing.
 * - `held`: the one before it, not editable, for the moment the load takes.
 * - `loading`: skeletons, on a first load or a slow one.
 * - `missing`: the page for a document that is not on this device.
 */
export type DocumentStage = "ready" | "held" | "loading" | "missing";

/** The open document of one kind, as its store has it. */
export interface OpenedDocument {
  id: string | undefined;
  status: OpenStatus;
}

interface DocumentStageParams {
  /** The document that the address names. */
  id: string;
  open: OpenedDocument;
  /** This editor showed a document before, so there is one to hold. */
  shown: boolean;
}

export function documentStage(params: DocumentStageParams): DocumentStage {
  const { id, open } = params;
  if (open.status === "missing") return "missing";
  if (open.id === id) return "ready";
  if (open.status === "loading" || !params.shown) return "loading";
  return "held";
}

interface EditorStageParams {
  address: DocumentRef;
  resume: OpenedDocument;
  letter: OpenedDocument;
  shown: boolean;
}

/**
 * The stage of the letter when the address names one, else of the résumé. A
 * move inside one résumé never shows skeletons: what is on screen stays until
 * the letter is there, also when that takes long.
 */
export function editorStage(params: EditorStageParams): DocumentStage {
  const { address, resume, shown } = params;
  const ofResume = documentStage({ id: address.id, open: resume, shown });
  if (!address.letters || ofResume === "missing") return ofResume;
  // The address of the letters goes on to one of them, or to the résumé.
  if (address.letterId === undefined) return shown ? "held" : "loading";
  const ofLetter = documentStage({
    id: address.letterId,
    open: params.letter,
    shown,
  });
  const waits = ofLetter === "loading" && shown && ofResume === "ready";
  return waits ? "held" : ofLetter;
}
