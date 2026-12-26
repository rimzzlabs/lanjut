import { Field, FieldError, FieldLabel } from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import { type Control, Controller } from "react-hook-form";
import {
  APPLICATION_TEXT_MAX_LENGTH,
  type ApplicationForm,
} from "@/lib/forms/application";

export function TrackerTextField(props: {
  control: Control<ApplicationForm>;
  name: "company" | "role";
  label: string;
  placeholder: string;
}) {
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
            <Input
              id={id}
              maxLength={APPLICATION_TEXT_MAX_LENGTH}
              placeholder={props.placeholder}
              aria-invalid={fieldState.invalid}
              {...field}
            />
            <FieldError errors={[fieldState.error]} />
          </Field>
        );
      }}
    />
  );
}
