import { SealCheckIcon } from "@phosphor-icons/react";
import { motion } from "motion/react";
import { useTranslations } from "use-intl";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

const ENTER = { opacity: 0, y: 4 };

/**
 * "60% ready", and "Ready to send" once every check passes. A narrow
 * preview shows the percent alone to save room; the full label stays for screen readers.
 */
export function EditorReadinessLabel(props: { percent: number }) {
  const t = useTranslations("editor.readiness");
  const reduceMotion = useReducedMotionPreference();
  const ready = props.percent === 100;

  return (
    <motion.span
      key={ready ? "ready" : "progress"}
      initial={reduceMotion ? false : ENTER}
      animate={{ opacity: 1, y: 0 }}
      className="inline-flex items-center gap-1.5 tabular-nums"
    >
      {ready && <SealCheckIcon weight="fill" className="text-primary-ink" />}
      <span className="@max-xl/dock:sr-only">
        {ready ? t("ready") : t("percent", { percent: props.percent })}
      </span>
      <span aria-hidden="true" className="@xl/dock:hidden">
        {t("percentShort", { percent: props.percent })}
      </span>
    </motion.span>
  );
}
