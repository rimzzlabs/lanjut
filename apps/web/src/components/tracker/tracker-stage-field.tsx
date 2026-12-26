import { APPLICATION_STAGES, type ApplicationStage } from "@lanjut/resume";
import { FieldSet } from "@lanjut/ui/components/field";
import { RadioCard } from "@lanjut/ui/components/radio-card";
import { RadioGroup } from "@lanjut/ui/components/radio-group";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import type { ApplicationForm } from "@/lib/forms/application";
import { TrackerSectionLegend } from "./tracker-section-legend";
import { STAGE_ICONS } from "./tracker-stage-meta";

function TrackerStageCard(props: { stage: ApplicationStage }) {
  const t = useTranslations("tracker");
  const StageIcon = STAGE_ICONS[props.stage];

  return (
    <RadioCard
      value={props.stage}
      className="flex-row items-center gap-3 px-3 py-2.5"
    >
      <span className="grid size-8 shrink-0 place-items-center rounded-md bg-muted text-muted-foreground transition-colors group-data-checked/radio-card:bg-primary/10 group-data-checked/radio-card:text-primary-ink">
        <StageIcon className="size-4" weight="bold" />
      </span>
      <span className="flex min-w-0 flex-col">
        <span className="text-sm font-medium">
          {t(`stages.${props.stage}`)}
        </span>
        <span className="text-xs text-muted-foreground">
          {t(`stageMeanings.${props.stage}`)}
        </span>
      </span>
    </RadioCard>
  );
}

/** The stage as one card per step, each with its icon and what it means. */
export function TrackerStageField(props: {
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
          <FieldSet>
            <TrackerSectionLegend>{t("stage")}</TrackerSectionLegend>
            <RadioGroup
              value={field.value}
              onValueChange={(value) => field.onChange(value)}
              className="grid gap-2 @md/field-group:grid-cols-2"
            >
              {APPLICATION_STAGES.map((stage) => (
                <TrackerStageCard key={stage} stage={stage} />
              ))}
            </RadioGroup>
          </FieldSet>
        );
      }}
    />
  );
}
