import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import { addTab, readTabs, removeTab, type TabIds } from "../resume-tabs";

interface ResumeTabsState {
  ids: TabIds;
  open: (id: string) => void;
  close: (id: string) => void;
  change: (update: (ids: TabIds) => TabIds) => void;
}

/**
 * The résumé tabs of this window: ids and their order, never content. They
 * live in `sessionStorage`, which survives a reload and belongs to one browser
 * tab, so two windows never overwrite each other's tabs.
 */
export const useResumeTabsStore = create<ResumeTabsState>()(
  persist(
    (set) => ({
      ids: [],
      open: (id) => set((state) => ({ ids: addTab(state.ids, id) })),
      close: (id) => set((state) => ({ ids: removeTab(state.ids, id) })),
      change: (update) => set((state) => ({ ids: update(state.ids) })),
    }),
    {
      name: "lanjut:resume-tabs",
      storage: createJSONStorage(() => sessionStorage),
      partialize: (state) => ({ ids: state.ids }),
      merge: (stored, state) => ({
        ...state,
        ids: readTabs((stored as Partial<ResumeTabsState> | undefined)?.ids),
      }),
    },
  ),
);
