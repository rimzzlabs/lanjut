import {
  Field,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import { A, F, O } from "@mobily/ts-belt";
import { Controller, type Path, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import { HeaderLinksField } from "@/components/shared/header-links-field";
import { PhoneNumberInput } from "@/components/shared/phone-number-input";
import type { PageTextAddress } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import type { PageTextEdit } from "@/lib/store/page-text-store";
import {
  applyPersonalValues,
  type PersonalFormValues,
  toPersonalValues,
} from "../resume-form-adapter-profile";
import { useSectionFormSync } from "../use-section-form-sync";
import { EditorSectionPersonalPhoto } from "./ed-section-personal-photo";

function personalPath(
  address: PageTextAddress,
): O.Option<Path<PersonalFormValues>> {
  if (address.kind === "header") {
    return O.Some(address.field as Path<PersonalFormValues>);
  }
  return address.kind === "link" ? O.Some("links") : O.None;
}

/** One field shows all the links, so an edit of one gives it the whole list. */
function personalValue(edit: PageTextEdit, values: PersonalFormValues) {
  const { address, value } = edit;
  if (address.kind !== "link") return value;
  return A.map(values.links, (link) =>
    link.id === address.linkId ? value : link,
  );
}

export function EditorSectionPersonalForm() {
  const open = useResumeStore((state) => state.open);
  const t = useTranslations("editor.personal");
  const form = useForm<PersonalFormValues>({
    defaultValues: open ? toPersonalValues(open) : undefined,
  });

  useSectionFormSync({
    form,
    write: applyPersonalValues,
    pathOf: personalPath,
    formValue: personalValue,
  });

  if (!open) return null;

  return (
    <form>
      <FieldGroup>
        <FieldSet>
          <FieldLegend variant="label" className="sr-only">
            {t("personalInfo")}
          </FieldLegend>
          <FieldDescription className="sr-only">
            {t("personalInfoDesc")}
          </FieldDescription>
          <FieldGroup>
            <EditorSectionPersonalPhoto />
            <div className="grid grid-cols-2 gap-3">
              <Controller
                control={form.control}
                name="firstName"
                render={(controller) => {
                  const { field, fieldState } = controller;
                  return (
                    <Field>
                      <FieldLabel htmlFor={field.name}>
                        {t("firstName")}
                      </FieldLabel>
                      <Input
                        placeholder={t("firstNamePlaceholder")}
                        {...field}
                        id={field.name}
                      />
                      <FieldError errors={[fieldState.error]} />
                    </Field>
                  );
                }}
              />
              <Controller
                control={form.control}
                name="lastName"
                render={(controller) => {
                  const { field, fieldState } = controller;
                  return (
                    <Field>
                      <FieldLabel htmlFor={field.name}>
                        {t("lastName")}
                      </FieldLabel>
                      <Input
                        placeholder={t("lastNamePlaceholder")}
                        {...field}
                        id={field.name}
                      />
                      <FieldError errors={[fieldState.error]} />
                    </Field>
                  );
                }}
              />
            </div>

            <Controller
              control={form.control}
              name="jobTitle"
              render={(controller) => {
                const { field, fieldState } = controller;
                return (
                  <Field>
                    <FieldLabel htmlFor={field.name}>
                      {t("jobTitle")}
                    </FieldLabel>
                    <Input
                      placeholder={t("jobTitlePlaceholder")}
                      {...field}
                      id={field.name}
                    />
                    <FieldError errors={[fieldState.error]} />
                  </Field>
                );
              }}
            />
          </FieldGroup>
        </FieldSet>

        <FieldSet>
          <FieldLegend variant="label" className="sr-only">
            {t("contactInfo")}
          </FieldLegend>
          <FieldDescription className="sr-only">
            {t("contactInfoDesc")}
          </FieldDescription>
          <FieldGroup>
            <Controller
              control={form.control}
              name="email"
              render={(controller) => {
                const { field, fieldState } = controller;
                return (
                  <Field>
                    <FieldLabel htmlFor={field.name}>{t("email")}</FieldLabel>
                    <Input
                      placeholder={t("emailPlaceholder")}
                      {...field}
                      id={field.name}
                    />
                    <FieldError errors={[fieldState.error]} />
                  </Field>
                );
              }}
            />
            <Controller
              control={form.control}
              name="links"
              render={(controller) => {
                const { field } = controller;
                return (
                  <HeaderLinksField
                    value={field.value}
                    onChange={(links) => field.onChange(F.toMutable(links))}
                    onBlur={field.onBlur}
                  />
                );
              }}
            />
          </FieldGroup>
        </FieldSet>

        <FieldSet>
          <FieldLegend variant="label" className="sr-only">
            {t("location")}
          </FieldLegend>
          <FieldDescription className="sr-only">
            {t("locationDesc")}
          </FieldDescription>
          <FieldGroup>
            <div className="grid grid-cols-2 gap-x-3 gap-y-7">
              <Controller
                control={form.control}
                name="city"
                render={(controller) => {
                  const { field, fieldState } = controller;
                  return (
                    <Field>
                      <FieldLabel htmlFor={field.name}>
                        {t("cityState")}
                      </FieldLabel>
                      <Input
                        placeholder={t("cityStatePlaceholder")}
                        {...field}
                        id={field.name}
                      />
                      <FieldError errors={[fieldState.error]} />
                    </Field>
                  );
                }}
              />
              <Controller
                control={form.control}
                name="country"
                render={(controller) => {
                  const { field, fieldState } = controller;
                  return (
                    <Field>
                      <FieldLabel htmlFor={field.name}>
                        {t("country")}
                      </FieldLabel>
                      <Input
                        placeholder={t("countryPlaceholder")}
                        {...field}
                        id={field.name}
                      />
                      <FieldError errors={[fieldState.error]} />
                    </Field>
                  );
                }}
              />
            </div>
          </FieldGroup>
        </FieldSet>

        <Controller
          control={form.control}
          name="phone"
          render={(controller) => {
            const { field, fieldState } = controller;
            return (
              <Field>
                <FieldLabel htmlFor={field.name}>{t("phone")}</FieldLabel>
                <PhoneNumberInput
                  id={field.name}
                  value={field.value}
                  placeholder={t("phonePlaceholder")}
                  onChange={field.onChange}
                  onBlur={field.onBlur}
                />
                <FieldDescription>{t("phoneOptional")}</FieldDescription>
                <FieldError errors={[fieldState.error]} />
              </Field>
            );
          }}
        />
      </FieldGroup>
    </form>
  );
}
