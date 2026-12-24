import { motion } from "motion/react";
import type { ReactNode } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

/**
 * Fades the chosen profile in when the person opens another one, so the
 * form swap reads as a change of profile. The first render shows at once.
 */
export function PlatformProfilesFade(props: { children: ReactNode }) {
  const reduceMotion = useReducedMotionPreference();

  return (
    <motion.div
      initial={reduceMotion ? false : { opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className="min-w-0"
    >
      {props.children}
    </motion.div>
  );
}
