import { FieldGroup, FieldSet } from "@lanjut/ui/components/field";
import type { Control } from "react-hook-form";
import { useTranslations } from "use-intl";
import type { ApplicationForm } from "@/lib/forms/application";
import { TrackerLetterField } from "./tracker-letter-field";
import { TrackerLinkField } from "./tracker-link-field";
import { TrackerResumeField } from "./tracker-resume-field";
import { TrackerSectionLegend } from "./tracker-section-legend";
import { TrackerTextField } from "./tracker-text-field";

/** What the job is and where to find it. Every required field sits here. */
export function TrackerDetailsTab(props: {
  control: Control<ApplicationForm>;
  onResumeChange: (resumeId: string) => void;
  onWriteLetter: () => Promise<void>;
}) {
  const t = useTranslations("tracker.form");

  return (
    <FieldGroup className="gap-8">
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
        <div className="@md/field-group:col-span-2">
          <TrackerResumeField
            control={props.control}
            onResumeChange={props.onResumeChange}
          />
        </div>
        <div className="@md/field-group:col-span-2">
          <TrackerLetterField
            control={props.control}
            onWriteLetter={props.onWriteLetter}
          />
        </div>
      </FieldGroup>
      <FieldSet className="gap-3">
        <TrackerSectionLegend>{t("linksSection")}</TrackerSectionLegend>
        <FieldGroup className="gap-3">
          <TrackerLinkField
            control={props.control}
            name="postingUrl"
            label={t("postingUrl")}
            placeholder={t("postingUrlPlaceholder")}
          />
          <TrackerLinkField
            control={props.control}
            name="portalUrl"
            label={t("portalUrl")}
            placeholder={t("portalUrlPlaceholder")}
          />
          <TrackerLinkField
            control={props.control}
            name="companyUrl"
            label={t("companyUrl")}
            placeholder={t("companyUrlPlaceholder")}
          />
        </FieldGroup>
      </FieldSet>
    </FieldGroup>
  );
}
