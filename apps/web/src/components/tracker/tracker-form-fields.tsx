import {
  FieldDescription,
  FieldGroup,
  FieldSeparator,
  FieldSet,
} from "@lanjut/ui/components/field";
import {
  BriefcaseIcon,
  BuildingsIcon,
  CompassIcon,
} from "@phosphor-icons/react";
import type { ReactNode } from "react";
import type { Control } from "react-hook-form";
import { useTranslations } from "use-intl";
import type { ApplicationForm } from "@/lib/forms/application";
import { TrackerLinkField } from "./tracker-link-field";
import { TrackerLongField } from "./tracker-long-field";
import { TrackerResumeField } from "./tracker-resume-field";
import { TrackerSectionLegend } from "./tracker-section-legend";
import { TrackerStageField } from "./tracker-stage-field";
import { TrackerTextField } from "./tracker-text-field";

interface TrackerFormFieldsProps {
  control: Control<ApplicationForm>;
  /** Shows under the job description it reads. */
  match: ReactNode;
}

function TrackerJobSection(props: { control: Control<ApplicationForm> }) {
  const t = useTranslations("tracker.form");

  return (
    <FieldSet>
      <TrackerSectionLegend>{t("jobSection")}</TrackerSectionLegend>
      <FieldGroup className="grid gap-4 @md/field-group:grid-cols-2">
        <TrackerTextField
          control={props.control}
          name="role"
          label={t("role")}
          placeholder={t("rolePlaceholder")}
        />
        <TrackerTextField
          control={props.control}
          name="company"
          label={t("company")}
          placeholder={t("companyPlaceholder")}
        />
      </FieldGroup>
    </FieldSet>
  );
}

function TrackerLinksSection(props: { control: Control<ApplicationForm> }) {
  const t = useTranslations("tracker.form");

  return (
    <FieldSet>
      <div className="flex flex-col gap-1">
        <TrackerSectionLegend className="mb-0">
          {t("linksSection")}
        </TrackerSectionLegend>
        <FieldDescription>{t("linksDescription")}</FieldDescription>
      </div>
      <FieldGroup className="gap-4">
        <TrackerLinkField
          control={props.control}
          name="postingUrl"
          label={t("postingUrl")}
          icon={BriefcaseIcon}
        />
        <TrackerLinkField
          control={props.control}
          name="portalUrl"
          label={t("portalUrl")}
          icon={CompassIcon}
          hint={t("portalUrlHint")}
        />
        <TrackerLinkField
          control={props.control}
          name="companyUrl"
          label={t("companyUrl")}
          icon={BuildingsIcon}
        />
      </FieldGroup>
    </FieldSet>
  );
}

function TrackerMatchSection(props: TrackerFormFieldsProps) {
  const t = useTranslations("tracker.form");

  return (
    <FieldSet>
      <TrackerSectionLegend>{t("matchSection")}</TrackerSectionLegend>
      <FieldGroup className="gap-4">
        <TrackerResumeField control={props.control} />
        <TrackerLongField
          control={props.control}
          name="postingText"
          label={t("postingText")}
          hint={t("postingTextHint")}
        />
        {props.match}
      </FieldGroup>
    </FieldSet>
  );
}

/**
 * The form in the order a person fills it: what the job is, where it
 * stands, where to find it, how the résumé fits, and their own notes.
 */
export function TrackerFormFields(props: TrackerFormFieldsProps) {
  const t = useTranslations("tracker.form");

  return (
    <FieldGroup className="gap-8">
      <TrackerJobSection control={props.control} />
      <FieldSeparator />
      <TrackerStageField control={props.control} />
      <FieldSeparator />
      <TrackerLinksSection control={props.control} />
      <FieldSeparator />
      <TrackerMatchSection control={props.control} match={props.match} />
      <FieldSeparator />
      <TrackerLongField
        control={props.control}
        name="notes"
        label={t("notes")}
      />
    </FieldGroup>
  );
}
