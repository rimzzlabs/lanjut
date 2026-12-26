import { motion } from "motion/react";
import type { ReactNode, Ref } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

const EASE = [0.22, 1, 0.36, 1] as const;
const ENTER_FROM = { opacity: 0, scale: 0.97 };
const SHOWN = { opacity: 1, scale: 1 };
const EXIT_TO = { opacity: 0, scale: 0.97 };
const EXIT_REDUCED = { opacity: 0 };

/**
 * One résumé in the grid or the list. A new sort or search moves each one to
 * its next place, and the ones a search drops fade out. Reduced motion keeps
 * the fade and drops the movement. Render it inside an `AnimatePresence`:
 * its `popLayout` mode measures a leaving item through the ref.
 */
export function PlatformResumeMotionItem(props: {
  as: "div" | "li";
  children: ReactNode;
  ref?: Ref<HTMLDivElement & HTMLLIElement>;
}) {
  const reduce = useReducedMotionPreference();
  const Element = props.as === "li" ? motion.li : motion.div;

  return (
    <Element
      ref={props.ref}
      layout={reduce ? false : "position"}
      initial={reduce ? false : ENTER_FROM}
      animate={SHOWN}
      exit={reduce ? EXIT_REDUCED : EXIT_TO}
      transition={{ duration: reduce ? 0 : 0.32, ease: EASE }}
    >
      {props.children}
    </Element>
  );
}
