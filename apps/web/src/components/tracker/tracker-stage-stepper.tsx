import { APPLICATION_STAGES, type ApplicationStage } from "@lanjut/resume";
import { RadioCard } from "@lanjut/ui/components/radio-card";
import { RadioGroup } from "@lanjut/ui/components/radio-group";
import { cn } from "@lanjut/ui/lib/utils";
import { AnimatePresence, motion } from "motion/react";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import type { ApplicationForm } from "@/lib/forms/application";
import { STAGE_ICONS } from "./tracker-stage-meta";

const MARK_SPRING = { type: "spring", stiffness: 520, damping: 42 } as const;
const INSTANT = { duration: 0 };
const EASE = [0.22, 1, 0.36, 1] as const;

function TrackerStageStep(props: {
  stage: ApplicationStage;
  checked: boolean;
}) {
  const t = useTranslations("tracker.stages");
  const reduce = useReducedMotionPreference();
  const StageIcon = STAGE_ICONS[props.stage];
  const closed = props.stage === "rejected";

  return (
    <RadioCard
      value={props.stage}
      className="relative isolate items-center gap-1 rounded-md border-0 px-1 py-2 text-muted-foreground hover:text-foreground data-checked:text-foreground data-checked:ring-0"
    >
      {props.checked && (
        <motion.span
          aria-hidden="true"
          layoutId="tracker-stage-mark"
          transition={reduce ? INSTANT : MARK_SPRING}
          className="absolute inset-0 -z-10 rounded-md bg-background shadow-xs ring-1 ring-foreground/10"
        />
      )}
      <StageIcon
        weight={props.checked ? "fill" : "regular"}
        className={cn(
          "size-5 transition-colors duration-(--motion-2)",
          props.checked && !closed && "text-primary-ink",
          props.checked && closed && "text-destructive",
        )}
      />
      <span className="text-xs font-medium">{t(props.stage)}</span>
    </RadioCard>
  );
}

function TrackerStageMeaning(props: { stage: ApplicationStage }) {
  const t = useTranslations("tracker.stageMeanings");
  const reduce = useReducedMotionPreference();

  return (
    <div className="relative h-5 overflow-hidden">
      <AnimatePresence initial={false} mode="popLayout">
        <motion.p
          key={props.stage}
          initial={reduce ? { opacity: 0 } : { opacity: 0, y: 6 }}
          animate={{ opacity: 1, y: 0 }}
          exit={reduce ? { opacity: 0 } : { opacity: 0, y: -6 }}
          transition={{ duration: reduce ? 0 : 0.2, ease: EASE }}
          className="text-center text-sm text-muted-foreground"
        >
          {t(props.stage)}
        </motion.p>
      </AnimatePresence>
    </div>
  );
}

/**
 * The stage as one slim row. The raised mark slides to the chosen stage, and
 * the line under it says what that stage means.
 */
export function TrackerStageStepper(props: {
  control: Control<ApplicationForm>;
}) {
  const t = useTranslations("tracker.form");

  return (
    <Controller
      control={props.control}
      name="stage"
      render={(controller) => {
        const { field } = controller;
        return (
          <div className="flex flex-col gap-2">
            <RadioGroup
              aria-label={t("stage")}
              value={field.value}
              onValueChange={(value) => field.onChange(value)}
              className="grid grid-cols-5 gap-1 rounded-lg bg-muted p-1"
            >
              {APPLICATION_STAGES.map((stage) => (
                <TrackerStageStep
                  key={stage}
                  stage={stage}
                  checked={field.value === stage}
                />
              ))}
            </RadioGroup>
            <TrackerStageMeaning stage={field.value} />
          </div>
        );
      }}
    />
  );
}
