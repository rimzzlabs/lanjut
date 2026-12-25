import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@lanjut/ui/components/field";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { PhoneNumberInput } from "@/components/shared/phone-number-input";
import type { ProfileForm } from "@/lib/forms/profile";

/** The phone number, optional and last, as in the editor's form. */
export function ProfileFormPhone(props: { control: Control<ProfileForm> }) {
  const t = useTranslations("editor.personal");

  return (
    <Controller
      control={props.control}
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
  );
}
