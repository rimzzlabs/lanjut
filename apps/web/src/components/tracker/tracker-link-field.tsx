import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@lanjut/ui/components/field";
import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
} from "@lanjut/ui/components/input-group";
import { S } from "@mobily/ts-belt";
import { ArrowSquareOutIcon, type Icon } from "@phosphor-icons/react";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { ExternalLink } from "@/components/shared/external-link";
import {
  type ApplicationForm,
  type ApplicationLinkField,
  isWebUrl,
} from "@/lib/forms/application";

interface TrackerLinkFieldProps {
  control: Control<ApplicationForm>;
  name: ApplicationLinkField;
  label: string;
  icon: Icon;
  hint?: string;
}

/** A link field that opens its page once the address is valid. */
export function TrackerLinkField(props: TrackerLinkFieldProps) {
  const t = useTranslations("tracker.form");
  const id = `tracker-${props.name}`;
  const LinkIcon = props.icon;

  return (
    <Controller
      control={props.control}
      name={props.name}
      render={(controller) => {
        const { field, fieldState } = controller;
        const href = S.trim(field.value);
        return (
          <Field data-invalid={fieldState.invalid}>
            <FieldLabel htmlFor={id}>{props.label}</FieldLabel>
            <InputGroup>
              <InputGroupAddon>
                <LinkIcon />
              </InputGroupAddon>
              <InputGroupInput
                id={id}
                type="url"
                inputMode="url"
                placeholder="https://"
                aria-invalid={fieldState.invalid}
                {...field}
              />
              {isWebUrl(href) && (
                <InputGroupAddon align="inline-end">
                  <InputGroupButton
                    size="icon-xs"
                    nativeButton={false}
                    aria-label={t("openLink", { label: props.label })}
                    render={<ExternalLink href={href} />}
                  >
                    <ArrowSquareOutIcon />
                  </InputGroupButton>
                </InputGroupAddon>
              )}
            </InputGroup>
            {props.hint && <FieldDescription>{props.hint}</FieldDescription>}
            <FieldError errors={[fieldState.error]} />
          </Field>
        );
      }}
    />
  );
}
