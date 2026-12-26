import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from "@lanjut/ui/components/field";
import { Textarea } from "@lanjut/ui/components/textarea";
import { type Control, Controller } from "react-hook-form";
import {
  APPLICATION_NOTES_MAX_LENGTH,
  APPLICATION_POSTING_MAX_LENGTH,
  type ApplicationForm,
} from "@/lib/forms/application";

export function TrackerLongField(props: {
  control: Control<ApplicationForm>;
  name: "postingText" | "notes";
  label: string;
  hint?: string;
  placeholder?: string;
  /** The tab already names the field, so the label is for screen readers only. */
  hideLabel?: boolean;
}) {
  const id = `tracker-${props.name}`;
  const notes = props.name === "notes";

  return (
    <Controller
      control={props.control}
      name={props.name}
      render={(controller) => {
        const { field, fieldState } = controller;
        return (
          <Field data-invalid={fieldState.invalid}>
            <FieldLabel
              htmlFor={id}
              className={props.hideLabel ? "sr-only" : undefined}
            >
              {props.label}
            </FieldLabel>
            <Textarea
              id={id}
              rows={notes ? 12 : 10}
              placeholder={props.placeholder}
              maxLength={
                notes
                  ? APPLICATION_NOTES_MAX_LENGTH
                  : APPLICATION_POSTING_MAX_LENGTH
              }
              className={notes ? "min-h-64 resize-y" : "min-h-48 resize-y"}
              {...field}
            />
            {props.hint && <FieldDescription>{props.hint}</FieldDescription>}
            <FieldError errors={[fieldState.error]} />
          </Field>
        );
      }}
    />
  );
}
