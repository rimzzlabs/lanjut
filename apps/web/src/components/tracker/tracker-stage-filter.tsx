import type { Application } from "@lanjut/resume";
import {
  Tabs,
  TabsIndicator,
  TabsList,
  TabsTrigger,
} from "@lanjut/ui/components/tabs";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import {
  STAGE_FILTERS,
  type StageFilter,
  useTrackerStage,
} from "@/hooks/use-tracker-stage";

function countFor(
  applications: ReadonlyArray<Application>,
  filter: StageFilter,
): number {
  if (filter === "all") return A.length(applications);
  return A.length(A.filter(applications, (item) => item.stage === filter));
}

/** Tabs that narrow the list to one stage, each with its count. */
export function TrackerStageFilter(props: {
  applications: ReadonlyArray<Application>;
}) {
  const t = useTranslations("tracker");
  const [stage, setStage] = useTrackerStage();

  return (
    <Tabs
      value={stage}
      onValueChange={(value) => void setStage(value as StageFilter)}
    >
      <TabsList variant="slide" className="max-w-full overflow-x-auto">
        {STAGE_FILTERS.map((filter) => (
          <TabsTrigger key={filter} value={filter}>
            {filter === "all" ? t("allStages") : t(`stages.${filter}`)}
            <span className="text-muted-foreground tabular-nums">
              {countFor(props.applications, filter)}
            </span>
          </TabsTrigger>
        ))}
        <TabsIndicator />
      </TabsList>
    </Tabs>
  );
}
