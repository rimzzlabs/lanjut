import { motion } from "motion/react";
import type { CSSProperties, ReactNode } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

const EASE = [0.22, 1, 0.36, 1] as const;

interface ResumeAnimatedBlockProps {
  layoutDependency: string;
  /** Enters and leaves a page at once: its caret must never fade out. */
  still?: boolean;
  style?: CSSProperties;
  children: ReactNode;
}

const ENTER_FROM = { opacity: 0, y: 8 };

/**
 * Animates a preview block entering, leaving, and shifting as sections are
 * shown, hidden, added, or removed. `layoutDependency` is the page's block-id
 * signature, so position FLIPs only run when the set of blocks changes and
 * never while typing merely reflows content within existing blocks.
 */
export function ResumeAnimatedBlock(props: ResumeAnimatedBlockProps) {
  const reduce = useReducedMotionPreference();
  const cut = reduce || props.still;

  return (
    <motion.div
      layout={reduce ? false : "position"}
      layoutDependency={props.layoutDependency}
      initial={cut ? false : ENTER_FROM}
      animate={{ opacity: 1, y: 0 }}
      exit={{
        y: 8,
        opacity: 0,
        transition: { duration: cut ? 0 : 0.18, ease: "easeIn" },
      }}
      transition={{ duration: reduce ? 0 : 0.32, ease: EASE }}
      style={props.style}
    >
      {props.children}
    </motion.div>
  );
}
