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
import { F } from "@mobily/ts-belt";
import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import { HeaderLinksField } from "@/components/shared/header-links-field";
import { PhoneNumberInput } from "@/components/shared/phone-number-input";
import { useResumeStore } from "@/lib/store";
import {
  applyPersonalValues,
  type PersonalFormValues,
  toPersonalValues,
} from "../resume-form-adapter-profile";
import { EditorSectionPersonalPhoto } from "./ed-section-personal-photo";

export function EditorSectionPersonalForm() {
  const open = useResumeStore((state) => state.open);
  const updateOpen = useResumeStore((state) => state.updateOpen);
  const t = useTranslations("editor.personal");
  const form = useForm<PersonalFormValues>({
    defaultValues: open ? toPersonalValues(open) : undefined,
  });

  // Mirror every edit into the store as it happens (debounced persist is the
  // store's job); reading inside the subscription avoids stale form snapshots.
  useEffect(() => {
    const subscription = form.watch(() => {
      updateOpen((resume) => applyPersonalValues(resume, form.getValues()));
    });
    return () => subscription.unsubscribe();
  }, [form, updateOpen]);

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
