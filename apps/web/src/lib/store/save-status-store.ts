import { create } from "zustand";

/**
 * `outdated`: a newer build migrated the stored copy. `changed` and `deleted`:
 * another window wrote or deleted it since this window read it.
 */
export type SaveStatus =
  | "saved"
  | "saving"
  | "failed"
  | "outdated"
  | "changed"
  | "deleted";

interface SaveStatusState {
  status: SaveStatus;
  /** True for a moment after an edit is written, so the person sees it land. */
  justSaved: boolean;
  setStatus: (status: SaveStatus) => void;
  /** The last edit is written. `setStatus("saved")` says only that nothing waits. */
  confirmSaved: () => void;
}

const CONFIRM_MS = 2000;

let confirmation: ReturnType<typeof setTimeout> | undefined;

/** Where the open résumé's latest edit stands against IndexedDB. */
export const useSaveStatusStore = create<SaveStatusState>()((set) => ({
  status: "saved",
  justSaved: false,
  setStatus: (status) => {
    clearTimeout(confirmation);
    set({ status, justSaved: false });
  },
  confirmSaved: () => {
    clearTimeout(confirmation);
    set({ status: "saved", justSaved: true });
    confirmation = setTimeout(() => set({ justSaved: false }), CONFIRM_MS);
  },
}));
