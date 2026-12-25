import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import type { Profile } from "@lanjut/resume";
import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { Button } from "@lanjut/ui/components/button";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { Spinner } from "@lanjut/ui/components/spinner";
import { F } from "@mobily/ts-belt";
import { type FormEvent, useMemo, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import { RichTextField } from "@/components/editor/rich-text/rich-text-field";
import { HeaderLinksField } from "@/components/shared/header-links-field";
import { useValidationTranslator } from "@/hooks/use-validation-translator";
import {
  createProfileSchema,
  type ProfileForm as ProfileFormValues,
} from "@/lib/forms/profile";
import {
  applyProfileFormValues,
  toProfileFormValues,
} from "./profile-form-adapter";
import { ProfileFormPhone } from "./profile-form-phone";
import { ProfileFormPhoto } from "./profile-form-photo";
import { useSameNameCheck } from "./profile-form-same-name";
import { ProfileFormSameNameAlert } from "./profile-form-same-name-alert";
import { ProfileFormSameNameDialog } from "./profile-form-same-name-dialog";
import { useProfileFormSaving } from "./profile-form-saving";
import { ProfileFormText } from "./profile-form-text";

interface ProfileFormProps {
  profile: Profile;
  /** The button's label. An auto-saved form has no button. */
  submitLabel?: string;
  /** Resolves whether the profile was saved. A refused save keeps the form as typed. */
  onSubmit: (profile: Profile) => Promise<boolean>;
  /** Shows Cancel beside the submit button. */
  onCancel?: () => void;
  /** Save a short pause after each change, and on unmount, with no button. */
  autoSave?: boolean;
  /** Gets the typed profile on unmount while it has unsaved changes. */
  onLeave?: (profile: Profile) => void;
}

/**
 * A profile's name, then the personal information and the summary it fills
 * new résumés with. Remount it (via `key`) to load another profile, or a new
 * revision of this one.
 */
export function ProfileForm(props: ProfileFormProps) {
  const t = useTranslations();
  const tv = useValidationTranslator();
  const schema = useMemo(() => createProfileSchema(tv), [tv]);
  const form = useForm<ProfileFormValues>({
    resolver: standardSchemaResolver(schema),
    defaultValues: toProfileFormValues(props.profile),
  });
  const { isDirty, isSubmitting } = form.formState;
  const autoSave = props.autoSave ?? false;

  // The record clears before the save, because a save can unmount the form.
  // An auto-save keeps the fields as they are: the person may type on.
  const onSubmit = form.handleSubmit(async (values) => {
    saving.markSaved();
    const saved = await props.onSubmit(
      applyProfileFormValues(props.profile, values),
    );
    if (!saved) saving.markUnsaved();
    else if (!autoSave) form.reset(values);
  });

  const sameName = useSameNameCheck(form, props.profile.id);
  const [asking, setAsking] = useState(false);

  // A button save asks first when the name is another profile's.
  function submitWithCheck(event: FormEvent<HTMLFormElement>) {
    if (!sameName.unresolved) return void onSubmit(event);
    event.preventDefault();
    setAsking(true);
  }

  function keepName() {
    sameName.keep();
    if (autoSave) saving.saveNow();
  }

  const saving = useProfileFormSaving({
    form,
    submit: () => onSubmit(),
    autoSave,
    canAutoSave: () => !sameName.unresolved,
    onLeave: (values) =>
      props.onLeave?.(applyProfileFormValues(props.profile, values)),
  });

  return (
    <form onSubmit={submitWithCheck} className="flex flex-col gap-8">
      <FieldSet>
        <FieldLegend>{t("editor.personal.personalInfo")}</FieldLegend>
        <FieldGroup>
          <Controller
            control={form.control}
            name="photo"
            render={(controller) => (
              <ProfileFormPhoto
                value={controller.field.value}
                onChange={controller.field.onChange}
              />
            )}
          />
          <div className="grid gap-6 sm:grid-cols-2 sm:gap-3">
            <ProfileFormText
              control={form.control}
              name="firstName"
              label={t("editor.personal.firstName")}
              placeholder={t("editor.personal.firstNamePlaceholder")}
              required
            />
            <ProfileFormText
              control={form.control}
              name="lastName"
              label={t("editor.personal.lastName")}
              placeholder={t("editor.personal.lastNamePlaceholder")}
            />
          </div>
          {sameName.same && (
            <ProfileFormSameNameAlert
              name={sameName.otherName}
              kept={!sameName.unresolved}
              onKeep={keepName}
            />
          )}
          <ProfileFormText
            control={form.control}
            name="jobTitle"
            label={t("editor.personal.jobTitle")}
            placeholder={t("editor.personal.jobTitlePlaceholder")}
          />
          <ProfileFormText
            control={form.control}
            name="email"
            label={t("editor.personal.email")}
            placeholder={t("editor.personal.emailPlaceholder")}
          />
          <Controller
            control={form.control}
            name="links"
            render={(controller) => (
              <HeaderLinksField
                value={controller.field.value}
                onChange={(links) =>
                  controller.field.onChange(F.toMutable(links))
                }
                onBlur={controller.field.onBlur}
              />
            )}
          />
          <div className="grid grid-cols-2 gap-x-3 gap-y-6">
            <ProfileFormText
              control={form.control}
              name="city"
              label={t("editor.personal.cityState")}
              placeholder={t("editor.personal.cityStatePlaceholder")}
            />
            <ProfileFormText
              control={form.control}
              name="country"
              label={t("editor.personal.country")}
              placeholder={t("editor.personal.countryPlaceholder")}
            />
          </div>
          <ProfileFormPhone control={form.control} />
        </FieldGroup>
      </FieldSet>

      <Controller
        control={form.control}
        name="summary"
        render={(controller) => {
          const { field, fieldState } = controller;
          return (
            <Field>
              <FieldLabel htmlFor={field.name}>
                {t("editor.summary.label")}
              </FieldLabel>
              <RichTextField
                id={field.name}
                value={field.value}
                features={PROSE_FEATURES}
                placeholder={t("editor.summary.placeholder")}
                onChange={field.onChange}
                onBlur={field.onBlur}
              />
              <FieldError errors={[fieldState.error]} />
            </Field>
          );
        }}
      />

      {!autoSave && (
        <div className="flex justify-end gap-2">
          {props.onCancel && (
            <Button type="button" variant="outline" onClick={props.onCancel}>
              {t("forms.common.cancel")}
            </Button>
          )}
          <Button type="submit" disabled={!isDirty || isSubmitting}>
            {isSubmitting && <Spinner data-icon="inline-start" />}
            {props.submitLabel}
          </Button>
        </div>
      )}
      <ProfileFormSameNameDialog
        open={asking}
        name={sameName.otherName}
        onOpenChange={setAsking}
        onConfirm={() => {
          sameName.keep();
          void onSubmit();
        }}
      />
    </form>
  );
}
