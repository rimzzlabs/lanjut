import { motion } from "motion/react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

const INSTANT = { duration: 0 };
const MARK_SPRING = { type: "spring", stiffness: 520, damping: 42 } as const;

/**
 * The classes a sidebar button needs to carry the active mark: the mark draws
 * the active background, so the button drops its own, and the active icon
 * takes the brand ink.
 */
export const ACTIVE_MARK_BUTTON =
  "relative isolate data-active:bg-transparent data-active:hover:bg-sidebar-accent/60 data-active:[&_svg]:text-primary-ink";

/**
 * The raised background of the active sidebar item. Every item shares one
 * layout id, so the mark slides from the item that was active to the next.
 */
export function PlatformSidebarActiveMark() {
  const reduce = useReducedMotionPreference();

  return (
    <motion.span
      aria-hidden="true"
      layoutId="platform-sidebar-active"
      transition={reduce ? INSTANT : MARK_SPRING}
      className="absolute inset-0 -z-10 rounded-md bg-white shadow-[0_1px_2px_rgb(0_0_0/0.08),0_2px_6px_-2px_rgb(0_0_0/0.1)] ring-1 ring-foreground/12 dark:bg-white/8 dark:shadow-none dark:ring-white/10"
    />
  );
}
