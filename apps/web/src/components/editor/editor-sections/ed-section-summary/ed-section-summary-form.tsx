import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
} from "@lanjut/ui/components/field";
import { O, pipe } from "@mobily/ts-belt";
import { Controller, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import type { PageTextAddress } from "@/lib/page-text";
import { pageTextName } from "@/lib/page-text-names";
import { useResumeStore } from "@/lib/store";
import { RichTextField } from "../../rich-text/rich-text-field";
import {
  applySummaryValues,
  type SummaryFormValues,
  toSummaryValues,
} from "../resume-form-adapter-profile";
import { useSectionFormSync } from "../use-section-form-sync";

function textPath(address: PageTextAddress) {
  return pipe(
    O.fromNullable(useResumeStore.getState().open),
    O.filter((open) => pageTextName(open, address).kind === "summary"),
    O.map(() => "summary" as const),
  );
}

export function EditorSectionSummaryForm() {
  const open = useResumeStore((state) => state.open);
  const t = useTranslations("editor.summary");
  const form = useForm<SummaryFormValues>({
    defaultValues: open ? toSummaryValues(open) : undefined,
  });

  useSectionFormSync({ form, write: applySummaryValues, pathOf: textPath });

  if (!open) return null;

  return (
    <form>
      <FieldGroup>
        <Controller
          control={form.control}
          name="summary"
          render={(controller) => {
            const { field, fieldState } = controller;
            return (
              <Field>
                <FieldLabel htmlFor={field.name}>{t("label")}</FieldLabel>
                <RichTextField
                  id={field.name}
                  value={field.value}
                  features={PROSE_FEATURES}
                  placeholder={t("placeholder")}
                  onChange={field.onChange}
                  onBlur={field.onBlur}
                />
                <FieldError errors={[fieldState.error]} />
              </Field>
            );
          }}
        />
      </FieldGroup>
    </form>
  );
}
