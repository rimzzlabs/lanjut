import { emptyRichTextValue } from "@lanjut/resume";
import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
} from "@lanjut/ui/components/field";
import { A, O } from "@mobily/ts-belt";
import { Controller, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import { useResumeStore } from "@/lib/store";
import { RichTextField } from "../../rich-text/rich-text-field";
import {
  applyCustomBodyValues,
  type CustomBodyFormValues,
  toCustomBodyValues,
} from "../resume-form-adapter-custom";
import { useSectionFormSync } from "../use-section-form-sync";

// Read the section once at mount (via getState, not a subscription): the form
// owns its state afterward and the store is synced through the watch below.
function initialValues(sectionId: string): CustomBodyFormValues {
  const section = A.find(
    useResumeStore.getState().open?.sections ?? [],
    (s) => s.id === sectionId,
  );
  if (O.isNone(section) || section.type !== "custom")
    return { body: emptyRichTextValue() };
  return toCustomBodyValues(section);
}

interface EditorSectionCustomBodyFormProps {
  sectionId: string;
}

export function EditorSectionCustomBodyForm(
  props: EditorSectionCustomBodyFormProps,
) {
  const t = useTranslations("editor.custom");

  const form = useForm<CustomBodyFormValues>({
    defaultValues: initialValues(props.sectionId),
  });

  useSectionFormSync({
    form,
    write: (resume, values) =>
      applyCustomBodyValues(props.sectionId, values)(resume),
    pathOf: (address) =>
      address.kind === "entry" && address.sectionId === props.sectionId
        ? O.Some("body")
        : O.None,
  });

  return (
    <form>
      <FieldGroup>
        <Controller
          control={form.control}
          name="body"
          render={(controller) => {
            const { field, fieldState } = controller;
            return (
              <Field>
                <FieldLabel htmlFor={field.name}>{t("bodyLabel")}</FieldLabel>
                <RichTextField
                  id={field.name}
                  value={field.value}
                  features={PROSE_FEATURES}
                  placeholder={t("bodyPlaceholder")}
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
