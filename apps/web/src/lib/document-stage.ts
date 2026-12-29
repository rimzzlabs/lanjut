import type { OpenStatus } from "./store/resume-store-state";

/**
 * What the editor shows for the résumé that its address names.
 * - `ready`: that résumé, open for editing.
 * - `held`: the one before it, not editable, for the moment the load takes.
 * - `loading`: skeletons, on a first load or a slow one.
 * - `missing`: the page for a résumé that is not on this device.
 */
export type DocumentStage = "ready" | "held" | "loading" | "missing";

interface DocumentStageParams {
  /** The résumé that the address names. */
  id: string;
  openId: string | undefined;
  openStatus: OpenStatus;
  /** This editor showed a résumé before, so there is one to hold. */
  shown: boolean;
}

export function documentStage(params: DocumentStageParams): DocumentStage {
  if (params.openStatus === "missing") return "missing";
  if (params.openId === params.id) return "ready";
  if (params.openStatus === "loading" || !params.shown) return "loading";
  return "held";
}
