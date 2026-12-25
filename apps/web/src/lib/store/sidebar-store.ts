import type { Locale } from "@lanjut/i18n/routing";
import { create } from "zustand";
import { persist } from "zustand/middleware";

// Must match MOBILE_BREAKPOINT in hooks/use-mobile.ts; below it the sidebar
// renders as a sheet controlled via `mobileControl`, not `open`.
const MOBILE_QUERY = "(max-width: 767px)";

/** Whether the sidebar renders as a sheet, below md. */
export function isSidebarSheet(): boolean {
  return window.matchMedia(MOBILE_QUERY).matches;
}

/** Holds `expanded` or `collapsed`. The head script in src/scripts/preferences.js reads it. */
export const SIDEBAR_STATE_KEY = "lanjut:sidebar-state";

/**
 * Saves the sidebar state where the head script finds it on the next page
 * load, and marks it on <html> for the width rules in globals.css.
 */
function saveSidebarState(open: boolean) {
  const state = open ? "expanded" : "collapsed";
  document.documentElement.dataset.sidebar = state;
  try {
    localStorage.setItem(SIDEBAR_STATE_KEY, state);
  } catch {
    // Storage can be blocked. The sidebar still works for this page.
  }
}

/** Holds the width in px the person dragged the sidebar to. The head script in src/scripts/preferences.js reads it. */
export const SIDEBAR_WIDTH_KEY = "lanjut:sidebar-width";

const PICK_PROPERTY = "--sidebar-pick";

/**
 * Saves the dragged width for the next page load, and sets it on <html>, where
 * the clamp of the sidebar wrapper reads it. No width means the smallest.
 */
function saveSidebarWidth(width: number | null) {
  const root = document.documentElement;
  if (width === null) root.style.removeProperty(PICK_PROPERTY);
  else root.style.setProperty(PICK_PROPERTY, `${width}px`);
  try {
    if (width === null) localStorage.removeItem(SIDEBAR_WIDTH_KEY);
    else localStorage.setItem(SIDEBAR_WIDTH_KEY, String(width));
  } catch {
    // Storage can be blocked. The width still holds for this page.
  }
}

/** The width the head script set on <html>, if any. */
function savedWidth(): number | null {
  if (typeof document === "undefined") return null;
  const value = Number.parseFloat(
    document.documentElement.style.getPropertyValue(PICK_PROPERTY),
  );
  return Number.isNaN(value) ? null : value;
}

/** The state the head script read from storage. A build has no document, and it renders expanded. */
function savedOpen(): boolean {
  if (typeof document === "undefined") return true;
  return document.documentElement.dataset.sidebar !== "collapsed";
}

interface SidebarStoreState {
  open: boolean;
  setOpen: (open: boolean) => void;
  width: number | null;
  setWidth: (width: number | null) => void;
  locale: Locale | null;
  setLocale: (locale: Locale) => void;
  mobileControl: ((open: boolean) => void) | null;
  registerMobileControl: (control: ((open: boolean) => void) | null) => void;
  ensureVisible: (visible: boolean) => void;
}

export const useSidebarStore = create<SidebarStoreState>()(
  persist(
    (set, get) => ({
      open: savedOpen(),
      setOpen: (open) => {
        set({ open });
        saveSidebarState(open);
      },
      width: savedWidth(),
      setWidth: (width) => {
        set({ width });
        saveSidebarWidth(width);
      },
      locale: null,
      setLocale: (locale) => set({ locale }),
      mobileControl: null,
      registerMobileControl: (control) => set({ mobileControl: control }),
      ensureVisible: (visible) => {
        if (isSidebarSheet()) {
          get().mobileControl?.(visible);
          return;
        }
        if (visible) get().setOpen(true);
      },
    }),
    {
      name: "lanjut:sidebar",
      skipHydration: true,
      // Version 0 also held `open`, which now lives under SIDEBAR_STATE_KEY.
      version: 1,
      migrate: (persisted) => ({
        locale: (persisted as { locale?: Locale | null }).locale ?? null,
      }),
      partialize: (state) => ({ locale: state.locale }),
    },
  ),
);
