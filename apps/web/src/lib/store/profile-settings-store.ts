import { create } from "zustand";

export type ProfileSettingsSection = "profile" | "new" | "preferences";

interface ProfileSettingsStoreState {
  open: boolean;
  section: ProfileSettingsSection;
  /** Open the profile sheet on one section. */
  openAt: (section: ProfileSettingsSection) => void;
  setOpen: (open: boolean) => void;
}

/** What the profile sheet shows, so any menu can open it. */
export const useProfileSettingsStore = create<ProfileSettingsStoreState>()(
  (set) => ({
    open: false,
    section: "profile",
    openAt: (section) => set({ open: true, section }),
    setOpen: (open) => set({ open }),
  }),
);
