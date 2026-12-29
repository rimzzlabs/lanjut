import { Field, FieldLabel } from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import {
  Popover,
  PopoverContent,
  PopoverTitle,
} from "@lanjut/ui/components/popover";
import { O } from "@mobily/ts-belt";
import { type ReactNode, useId, useState } from "react";
import { useTranslations } from "use-intl";
import { type PageTextAddress, readPageLine } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import { writePageText } from "@/lib/store/page-text-store";
import type { PageTextTarget } from "./page-text-context";

export interface PageFieldPanelProps {
  target: PageTextTarget;
  /** The printed value now. Null while the page does not show it. */
  find: () => HTMLElement | null;
  onEnd: () => void;
}

/** Follows the printed value, and stays at its last place when it is gone. */
function buildAnchor(find: () => HTMLElement | null) {
  const last = { rect: new DOMRect() };
  return {
    getBoundingClientRect: () => {
      const element = find();
      if (element) last.rect = element.getBoundingClientRect();
      return last.rect;
    },
  };
}

/**
 * The stored fields behind one printed value, in a popover at that value. Each
 * change goes to the résumé at once, as in the side panel.
 */
export function PageFieldPanel(props: PageFieldPanelProps) {
  const { target } = props;
  const [open, setOpen] = useState(true);
  const [anchor] = useState(() => buildAnchor(props.find));

  return (
    <Popover
      open={open}
      onOpenChange={setOpen}
      onOpenChangeComplete={(isOpen) => {
        if (!isOpen) props.onEnd();
      }}
    >
      <PopoverContent
        anchor={anchor}
        align="start"
        className="w-80"
        finalFocus={() => props.find() ?? true}
      >
        <PopoverTitle>{target.label}</PopoverTitle>
        <form
          className="flex flex-col gap-3"
          onSubmit={(event) => {
            event.preventDefault();
            setOpen(false);
          }}
        >
          <PageFieldInputs target={target} />
          {/* Enter in a form with several inputs needs a submit button. */}
          <button type="submit" hidden />
        </form>
      </PopoverContent>
    </Popover>
  );
}

function PageFieldInputs(props: { target: PageTextTarget }) {
  const { place } = props.target;
  if (place.part === "name") return <NameInputs />;
  return null;
}

function NameInputs() {
  const t = useTranslations("editor.personal");
  return (
    <>
      <PageFieldInput
        label={t("firstName")}
        address={{ kind: "header", field: "firstName" }}
      />
      <PageFieldInput
        label={t("lastName")}
        address={{ kind: "header", field: "lastName" }}
      />
    </>
  );
}

interface StoredLine {
  id: string;
  value: string;
  onChange: (value: string) => void;
}

interface PageFieldInputProps {
  label: string;
  address: PageTextAddress;
  /** Another input than the plain one. */
  children?: (stored: StoredLine) => ReactNode;
}

/** One stored field with its label. */
function PageFieldInput(props: PageFieldInputProps) {
  const { address } = props;
  const id = useId();
  const value = useResumeStore((state) => {
    if (!state.open) return "";
    return O.getWithDefault(readPageLine(state.open, address), "");
  });
  const onChange = (next: string) =>
    void writePageText({ address, value: next });

  return (
    <Field>
      <FieldLabel htmlFor={id}>{props.label}</FieldLabel>
      {props.children?.({ id, value, onChange }) ?? (
        <Input
          id={id}
          value={value}
          autoComplete="off"
          onChange={(event) => onChange(event.target.value)}
        />
      )}
    </Field>
  );
}
