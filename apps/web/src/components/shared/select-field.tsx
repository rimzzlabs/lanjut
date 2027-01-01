import {
  Field,
  FieldDescription,
  FieldLabel,
} from "@lanjut/ui/components/field";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";

export interface SelectFieldItem {
  value: string;
  label: string;
}

interface SelectFieldProps {
  id: string;
  label: string;
  description?: string;
  items: ReadonlyArray<SelectFieldItem>;
  value: string | null;
  onValueChange: (value: string) => void;
  /** Shows while nothing is chosen. */
  placeholder?: string;
  disabled?: boolean;
}

/** A labelled select of one group. */
export function SelectField(props: SelectFieldProps) {
  const descriptionId = `${props.id}-description`;

  return (
    <Field>
      <FieldLabel htmlFor={props.id}>{props.label}</FieldLabel>
      <Select
        items={props.items}
        value={props.value}
        disabled={props.disabled}
        onValueChange={(value) => {
          if (value !== null) props.onValueChange(value);
        }}
      >
        <SelectTrigger
          id={props.id}
          className="w-full"
          aria-describedby={props.description ? descriptionId : undefined}
        >
          <SelectValue placeholder={props.placeholder} />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            {props.items.map((item) => (
              <SelectItem key={item.value} value={item.value}>
                {item.label}
              </SelectItem>
            ))}
          </SelectGroup>
        </SelectContent>
      </Select>
      {props.description && (
        <FieldDescription id={descriptionId}>
          {props.description}
        </FieldDescription>
      )}
    </Field>
  );
}
