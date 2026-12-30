/**
 * The shade of a quiet button on the strip of the tabs. No fill at rest. The
 * hover is the one of an inactive tab, because the ghost button's own is the
 * color of the active tab.
 */
export const STRIP_SHADE =
  "text-muted-foreground hover:bg-foreground/6 focus-visible:bg-foreground/6 focus-visible:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-expanded:bg-foreground/6 dark:hover:bg-foreground/6 dark:aria-expanded:bg-foreground/6";

/**
 * The box of the button at the end of the strip. For a finger it is 44px tall:
 * it takes the whole strip and 4px of the desk under it.
 */
export const DOCUMENT_BUTTON =
  "relative z-10 mb-1 h-7 min-w-0 shrink-0 gap-1 rounded-[min(var(--radius-md),8px)] border-0 px-2 text-sm font-medium pointer-coarse:after:absolute pointer-coarse:after:inset-x-0 pointer-coarse:after:-top-2 pointer-coarse:after:-bottom-2";
