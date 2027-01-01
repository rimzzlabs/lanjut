import {
  Field,
  FieldDescription,
  FieldLabel,
} from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import { O } from "@mobily/ts-belt";
import { useId } from "react";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { type PageTextAddress, readPageLine } from "@/lib/page-text";

/**
 * A plain text of the open letter and its writer. The store is the one owner
 * of the value, so the panel and the page always show the same.
 */
export function useLetterText(
  address: PageTextAddress,
): readonly [string, (value: string) => void] {
  const { writeText } = useOpenDocument();
  const value = useOpenState((state) =>
    state.open ? O.getWithDefault(readPageLine(state.open, address), "") : "",
  );
  return [value, (next) => writeText({ address, value: next })];
}

interface LetterTextFieldProps {
  address: PageTextAddress;
  label: string;
  /** A fixed id, for a field that something else points at. */
  id?: string;
  description?: string;
}

/** One text of the letter as a labelled input. */
export function LetterTextField(props: LetterTextFieldProps) {
  const ownId = useId();
  const id = props.id ?? ownId;
  const [value, setValue] = useLetterText(props.address);

  return (
    <Field>
      <FieldLabel htmlFor={id}>{props.label}</FieldLabel>
      <Input
        id={id}
        value={value}
        aria-describedby={props.description ? `${id}-hint` : undefined}
        onChange={(event) => setValue(event.target.value)}
      />
      {props.description && (
        <FieldDescription id={`${id}-hint`}>
          {props.description}
        </FieldDescription>
      )}
    </Field>
  );
}
