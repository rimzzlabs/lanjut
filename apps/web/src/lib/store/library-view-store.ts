import { create } from "zustand";
import { persist } from "zustand/middleware";

export type LibraryView = "grid" | "list";

interface LibraryViewStoreState {
  view: LibraryView;
  setView: (view: LibraryView) => void;
}

/** The head script in src/scripts/preferences.js reads the persisted view. */
export const useLibraryViewStore = create<LibraryViewStoreState>()(
  persist(
    (set) => ({
      view: "grid",
      setView: (view) => set({ view }),
    }),
    { name: "lanjut:library-view" },
  ),
);
