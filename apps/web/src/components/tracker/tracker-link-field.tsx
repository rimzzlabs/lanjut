import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@lanjut/ui/components/field";
import {
  InputGroupAddon,
  InputGroupButton,
} from "@lanjut/ui/components/input-group";
import { ArrowSquareOutIcon } from "@phosphor-icons/react";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { ExternalLink } from "@/components/shared/external-link";
import { UrlInput } from "@/components/shared/url-input";
import {
  type ApplicationForm,
  type ApplicationLinkField,
  isWebUrl,
  withHttps,
} from "@/lib/forms/application";

interface TrackerLinkFieldProps {
  control: Control<ApplicationForm>;
  name: ApplicationLinkField;
  label: string;
  placeholder: string;
  hint?: string;
}

function TrackerOpenLink(props: { href: string; label: string }) {
  const t = useTranslations("tracker.form");
  if (!isWebUrl(props.href)) return null;

  return (
    <InputGroupAddon align="inline-end">
      <InputGroupButton
        size="icon-xs"
        nativeButton={false}
        aria-label={t("openLink", { label: props.label })}
        render={<ExternalLink href={props.href} />}
      >
        <ArrowSquareOutIcon />
      </InputGroupButton>
    </InputGroupAddon>
  );
}

/**
 * A link field with `https://` fixed in front, as the résumé's link fields
 * have, so the person types or pastes only the address. It opens its page
 * once the address is valid.
 */
export function TrackerLinkField(props: TrackerLinkFieldProps) {
  const id = `tracker-${props.name}`;

  return (
    <Controller
      control={props.control}
      name={props.name}
      render={(controller) => {
        const { field, fieldState } = controller;
        return (
          <Field data-invalid={fieldState.invalid}>
            <FieldLabel htmlFor={id}>{props.label}</FieldLabel>
            <UrlInput
              id={id}
              value={field.value}
              placeholder={props.placeholder}
              aria-invalid={fieldState.invalid}
              onChange={field.onChange}
              onBlur={field.onBlur}
              end={
                <TrackerOpenLink
                  href={withHttps(field.value)}
                  label={props.label}
                />
              }
            />
            {props.hint && <FieldDescription>{props.hint}</FieldDescription>}
            <FieldError errors={[fieldState.error]} />
          </Field>
        );
      }}
    />
  );
}
