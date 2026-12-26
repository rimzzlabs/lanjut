import {
  type Application,
  type ApplicationStage,
  stageSince,
} from "@lanjut/resume";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { A, O } from "@mobily/ts-belt";
import { useFormatter, useTranslations } from "use-intl";
import { STAGE_ICONS } from "./tracker-stage-meta";

/** The steps an application moves through on the way to an offer. */
const STEPS: ReadonlyArray<ApplicationStage> = [
  "saved",
  "applied",
  "interview",
  "offer",
];

/** How many steps the stage has reached; a closed application reached none. */
function stepsReached(stage: ApplicationStage): number {
  if (stage === "rejected") return 0;
  const index = A.getIndexBy(STEPS, (step) => step === stage);
  return O.getWithDefault(index, -1) + 1;
}

function TrackerTrackSegments(props: { stage: ApplicationStage }) {
  const t = useTranslations("tracker");
  const closed = props.stage === "rejected";
  const reached = stepsReached(props.stage);
  const stageName = t(`stages.${props.stage}`);
  const progress = t("list.progress", { step: reached, stage: stageName });
  const label = closed ? stageName : progress;

  return (
    <div role="img" aria-label={label} className="flex w-24 shrink-0 gap-1">
      {STEPS.map((step, index) => (
        <span
          key={step}
          className={cn(
            "h-1.5 flex-1 rounded-full bg-foreground/10 transition-colors duration-(--motion-3)",
            index < reached && "bg-primary",
            closed && "bg-destructive/35",
          )}
        />
      ))}
    </div>
  );
}

/**
 * How far the application went, and how long ago it got there: the one line
 * that says whether it needs a nudge.
 */
export function TrackerStageTrack(props: { application: Application }) {
  const t = useTranslations("tracker");
  const formatter = useFormatter();
  const stage = props.application.stage;
  const StageIcon = STAGE_ICONS[stage];
  const since = stageSince(props.application);

  return (
    <div className="flex items-center gap-3">
      <TrackerTrackSegments stage={stage} />
      <p
        className={cn(
          "flex min-w-0 items-center gap-1.5 text-sm",
          stage === "rejected" ? "text-destructive" : "text-muted-foreground",
        )}
      >
        <StageIcon className="size-4 shrink-0" />
        {/* Above the card's stretched button, so a hover reaches it. */}
        <Tooltip>
          <TooltipTrigger
            render={
              <time dateTime={since} className="relative z-10 truncate" />
            }
          >
            {t("list.since", {
              stage: t(`stages.${stage}`),
              date: formatter.relativeTime(new Date(since), Date.now()),
            })}
          </TooltipTrigger>
          <TooltipContent>
            {formatter.dateTime(new Date(since), { dateStyle: "long" })}
          </TooltipContent>
        </Tooltip>
      </p>
    </div>
  );
}
