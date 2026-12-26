import { motion } from "motion/react";
import type { ReactNode } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

const EASE = [0.22, 1, 0.36, 1] as const;

/** A tab's content settles in from just below as the tab opens. */
export function TrackerTabFade(props: { children: ReactNode }) {
  const reduce = useReducedMotionPreference();

  return (
    <motion.div
      initial={reduce ? false : { opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.24, ease: EASE }}
    >
      {props.children}
    </motion.div>
  );
}
