import type { Application } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@lanjut/ui/components/dropdown-menu";
import { A } from "@mobily/ts-belt";
import { FunnelSimpleIcon, StackIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import {
  STAGE_FILTERS,
  type StageFilter,
  useTrackerStage,
} from "@/hooks/use-tracker-stage";
import { STAGE_ICONS } from "./tracker-stage-meta";

function countFor(
  applications: ReadonlyArray<Application>,
  filter: StageFilter,
): number {
  if (filter === "all") return A.length(applications);
  return A.length(A.filter(applications, (item) => item.stage === filter));
}

function TrackerStageMenuLabel(props: { filter: StageFilter }) {
  const t = useTranslations("tracker");
  if (props.filter === "all") return t("allStages");
  return t(`stages.${props.filter}`);
}

function TrackerStageMenuIcon(props: { filter: StageFilter }) {
  if (props.filter === "all") return <StackIcon />;
  const StageIcon = STAGE_ICONS[props.filter];
  return <StageIcon />;
}

/** Narrows the list to one stage. Each choice shows how many it holds. */
export function TrackerStageMenu(props: {
  applications: ReadonlyArray<Application>;
}) {
  const t = useTranslations("tracker.toolbar");
  const [stage, setStage] = useTrackerStage();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<Button variant="outline" className="shrink-0" />}
      >
        <FunnelSimpleIcon data-icon="inline-start" />
        <span className="max-sm:sr-only">
          <TrackerStageMenuLabel filter={stage} />
        </span>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-auto min-w-48">
        <DropdownMenuGroup>
          <DropdownMenuLabel>{t("stage")}</DropdownMenuLabel>
          <DropdownMenuRadioGroup
            value={stage}
            onValueChange={(value) => void setStage(value as StageFilter)}
          >
            {STAGE_FILTERS.map((filter) => (
              <DropdownMenuRadioItem key={filter} value={filter}>
                <TrackerStageMenuIcon filter={filter} />
                <TrackerStageMenuLabel filter={filter} />
                <span className="ml-auto pl-4 text-muted-foreground tabular-nums">
                  {countFor(props.applications, filter)}
                </span>
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
