import type { SaveStatus } from "./store/save-status-store";

export interface SaveState {
  status: SaveStatus;
  justSaved: boolean;
}

export const AT_REST: SaveState = { status: "saved", justSaved: false };

function isProblem(status: SaveStatus): boolean {
  return status !== "saved" && status !== "saving";
}

/**
 * What the tab of a résumé says about the résumé and its open letter together.
 * A problem comes first, then a save under way, then a save that just landed.
 */
export function tabSaveState(resume: SaveState, letter: SaveState): SaveState {
  if (isProblem(resume.status)) return resume;
  if (isProblem(letter.status)) return letter;
  if (resume.status === "saving") return resume;
  if (letter.status === "saving") return letter;
  return { status: "saved", justSaved: resume.justSaved || letter.justSaved };
}
