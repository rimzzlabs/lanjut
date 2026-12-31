// The sidebar width is a linear rule on the viewport, held between two rem
// bounds. CSS and the drag handle read the same numbers, so the clamp a drag
// computes is the clamp the browser draws.
const MIN = { floor: 13, base: 8.875, vw: 5.75, ceil: 18 };
const MAX = { vw: 25, ceil: 30 };

/** The `--sidebar-min`, `--sidebar-max`, and `--sidebar-width` values of the sidebar wrapper. */
export const SIDEBAR_WIDTH_VARS = {
  "--sidebar-min": `clamp(${MIN.floor}rem, ${MIN.base}rem + ${MIN.vw}vw, ${MIN.ceil}rem)`,
  "--sidebar-max": `max(var(--sidebar-min), min(${MAX.ceil}rem, ${MAX.vw}vw))`,
  "--sidebar-width":
    "clamp(var(--sidebar-min), var(--sidebar-pick, var(--sidebar-min)), var(--sidebar-max))",
};

export interface SidebarBounds {
  min: number;
  max: number;
}

function clamp(value: number, low: number, high: number): number {
  return Math.min(Math.max(value, low), high);
}

/** The bounds in px for a viewport width and a root font size, both in px. */
export function sidebarBounds(viewport: number, rem: number): SidebarBounds {
  const vw = viewport / 100;
  const min = clamp(
    MIN.base * rem + MIN.vw * vw,
    MIN.floor * rem,
    MIN.ceil * rem,
  );
  const max = Math.max(min, Math.min(MAX.ceil * rem, MAX.vw * vw));
  return { min, max };
}

/** The bounds for the current window. */
export function currentSidebarBounds(): SidebarBounds {
  const rem = Number.parseFloat(
    getComputedStyle(document.documentElement).fontSize,
  );
  return sidebarBounds(window.innerWidth, Number.isNaN(rem) ? 16 : rem);
}

export type SidebarHandleMove =
  | { kind: "fold" }
  | { kind: "unfold" }
  | { kind: "width"; width: number };

interface SidebarHandleState {
  /** The open state from before the move. */
  open: boolean;
  collapsed: boolean;
  /** The new share of the sidebar, 0 to 100. */
  share: number;
  /** The width in px that the sidebar and the page share. */
  total: number;
}

/**
 * What a move of the handle does. The width comes from the new share, because
 * the elements still have the old width when an arrow key reports its move. An
 * unfold carries no width: the sidebar goes back to the one the person chose.
 */
export function sidebarHandleMove(
  state: SidebarHandleState,
): SidebarHandleMove {
  if (state.collapsed) return { kind: "fold" };
  if (!state.open) return { kind: "unfold" };
  return {
    kind: "width",
    width: Math.round((state.share / 100) * state.total),
  };
}
