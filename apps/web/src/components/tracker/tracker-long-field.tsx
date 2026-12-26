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
            <FieldLabel htmlFor={id}>{props.label}</FieldLabel>
            <Textarea
              id={id}
              rows={notes ? 4 : 8}
              maxLength={
                notes
                  ? APPLICATION_NOTES_MAX_LENGTH
                  : APPLICATION_POSTING_MAX_LENGTH
              }
              className="resize-y"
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
