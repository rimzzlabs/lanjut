import type { ApplicationStage } from "@lanjut/resume";
import { Badge } from "@lanjut/ui/components/badge";
import { useTranslations } from "use-intl";
import { STAGE_BADGE_VARIANTS, STAGE_ICONS } from "./tracker-stage-meta";

export function TrackerStageBadge(props: {
  stage: ApplicationStage;
  className?: string;
}) {
  const t = useTranslations("tracker.stages");
  const StageIcon = STAGE_ICONS[props.stage];

  return (
    <Badge
      variant={STAGE_BADGE_VARIANTS[props.stage]}
      className={props.className}
    >
      <StageIcon data-icon="inline-start" weight="bold" />
      {t(props.stage)}
    </Badge>
  );
}
