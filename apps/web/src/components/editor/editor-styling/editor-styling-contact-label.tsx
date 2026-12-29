import { CONTACT_LABEL_MAX } from "@lanjut/resume/contact-labels";
import { Field, FieldLabel } from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import { useId } from "react";
import { useOpenDocument } from "@/hooks/use-open-document";
import { withContactLabel } from "./styling-values";

interface EditorStylingContactLabelProps {
  /** `email` or a link's id. */
  labelKey: string;
  /** What the contact is, such as "Email" or "GitHub". */
  name: string;
  address: string;
  label: string;
}

/** The text one contact shows in place of its address; empty shows the address. */
export function EditorStylingContactLabel(
  props: EditorStylingContactLabelProps,
) {
  const { update } = useOpenDocument();
  const id = useId();

  return (
    <Field>
      <FieldLabel htmlFor={id} className="font-normal text-muted-foreground">
        {props.name}
      </FieldLabel>
      <Input
        id={id}
        placeholder={props.address}
        maxLength={CONTACT_LABEL_MAX}
        autoComplete="off"
        value={props.label}
        onChange={(event) => {
          const label = event.target.value;
          update((document) =>
            withContactLabel(document, props.labelKey, label),
          );
        }}
      />
    </Field>
  );
}
