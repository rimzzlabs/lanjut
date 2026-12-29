import type { OpenStatus } from "./store/resume-store-state";

/**
 * What the editor shows for the document that its address names.
 * - `ready`: that document, open for editing.
 * - `held`: the one before it, not editable, for the moment the load takes.
 * - `loading`: skeletons, on a first load or a slow one.
 * - `missing`: the page for a document that is not on this device.
 */
export type DocumentStage = "ready" | "held" | "loading" | "missing";

interface DocumentStageParams {
  /** The document that the address names. */
  id: string;
  openId: string | undefined;
  openStatus: OpenStatus;
  /** This editor showed a document before, so there is one to hold. */
  shown: boolean;
}

export function documentStage(params: DocumentStageParams): DocumentStage {
  if (params.openStatus === "missing") return "missing";
  if (params.openId === params.id) return "ready";
  if (params.openStatus === "loading" || !params.shown) return "loading";
  return "held";
}
