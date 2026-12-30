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

/** The stage of the letter when the address names one, else of the résumé. */
export function editorStage(params: EditorStageParams): DocumentStage {
  const { address, resume, shown } = params;
  const ofResume = documentStage({ id: address.id, open: resume, shown });
  if (address.letterId === undefined || ofResume === "missing") return ofResume;
  return documentStage({ id: address.letterId, open: params.letter, shown });
}
