import { Field, FieldLabel } from "@lanjut/ui/components/field";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { A } from "@mobily/ts-belt";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { useProfileResumes } from "@/hooks/use-profile-resumes";
import type { ApplicationForm } from "@/lib/forms/application";

/** The select value of "no résumé linked". */
export const NO_RESUME = "none";

/** The trigger of the select, for the letter field, which needs a résumé first. */
export const TRACKER_RESUME_ID = "tracker-resume";

interface TrackerResumeFieldProps {
  control: Control<ApplicationForm>;
  /** The job goes to another résumé. */
  onResumeChange: (resumeId: string) => void;
}

export function TrackerResumeField(props: TrackerResumeFieldProps) {
  const t = useTranslations("tracker.form");
  const resumes = useProfileResumes();
  const items = A.prepend(
    A.map(resumes, (resume) => ({ value: resume.id, label: resume.title })),
    { value: NO_RESUME, label: t("resumeNone") },
  );

  return (
    <Controller
      control={props.control}
      name="resumeId"
      render={(controller) => {
        const { field } = controller;
        return (
          <Field>
            <FieldLabel htmlFor={TRACKER_RESUME_ID}>{t("resume")}</FieldLabel>
            <Select
              items={items}
              value={field.value}
              onValueChange={(value) => {
                field.onChange(value);
                props.onResumeChange(value ?? NO_RESUME);
              }}
            >
              <SelectTrigger id={TRACKER_RESUME_ID} className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectGroup>
                  {items.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                      {item.label}
                    </SelectItem>
                  ))}
                </SelectGroup>
              </SelectContent>
            </Select>
          </Field>
        );
      }}
    />
  );
}
