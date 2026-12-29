import {
  CONTACT_LABEL_MAX,
  EMAIL_LABEL_KEY,
} from "@lanjut/resume/contact-labels";
import { Field, FieldLabel } from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import { O } from "@mobily/ts-belt";
import { type ReactNode, useId, useState } from "react";
import { useTranslations } from "use-intl";
import { HeaderLinksRow } from "@/components/shared/header-links-row";
import { PhoneNumberInput } from "@/components/shared/phone-number-input";
import {
  type PageTextAddress,
  readPageLine,
  readPageLink,
} from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import { writePageText } from "@/lib/store/page-text-store";
import { withContactLabel } from "../editor-styling/styling-values";
import type { PageTextTarget } from "./page-text-context";

/** The inputs of the side panel for the fields that one text prints. */
export function PageFieldInputs(props: { target: PageTextTarget }) {
  const { place, address } = props.target;
  if (place.part === "name") return <NameInputs />;
  if (address.kind === "link") return <LinkInputs linkId={address.linkId} />;
  if (place.itemId === "phone") return <PhoneInput />;
  if (place.itemId === "email") return <EmailInputs />;
  if (place.itemId === "location") return <LocationInputs />;
  return null;
}

function NameInputs() {
  const t = useTranslations("editor.personal");
  return (
    <>
      <StoredInput
        label={t("firstName")}
        address={{ kind: "header", field: "firstName" }}
      />
      <StoredInput
        label={t("lastName")}
        address={{ kind: "header", field: "lastName" }}
      />
    </>
  );
}

function LocationInputs() {
  const t = useTranslations("editor.personal");
  return (
    <>
      <StoredInput
        label={t("cityState")}
        address={{ kind: "header", field: "city" }}
      />
      <StoredInput
        label={t("country")}
        address={{ kind: "header", field: "country" }}
      />
    </>
  );
}

function PhoneInput() {
  const t = useTranslations("editor.personal");
  return (
    <StoredInput
      label={t("phone")}
      address={{ kind: "header", field: "phone" }}
    >
      {(stored) => (
        <PhoneNumberInput
          id={stored.id}
          value={stored.value}
          placeholder={t("phonePlaceholder")}
          onChange={stored.onChange}
        />
      )}
    </StoredInput>
  );
}

function EmailInputs() {
  const t = useTranslations("editor.personal");
  return (
    <>
      <StoredInput
        label={t("email")}
        address={{ kind: "header", field: "email" }}
      />
      <LabelInput labelKey={EMAIL_LABEL_KEY} />
    </>
  );
}

function LinkInputs(props: { linkId: string }) {
  const { linkId } = props;
  const open = useResumeStore((state) => state.open);
  if (!open) return null;
  const link = readPageLink(open, linkId);
  if (O.isNone(link)) return null;
  return (
    <>
      <ul>
        <HeaderLinksRow
          link={link}
          onChange={(value) =>
            writePageText({ address: { kind: "link", linkId }, value })
          }
        />
      </ul>
      <LabelInput labelKey={linkId} />
    </>
  );
}

/** The text that prints in place of an address, when the person set one. */
function LabelInput(props: { labelKey: string }) {
  const { labelKey } = props;
  const t = useTranslations("editor.pageText");
  const id = useId();
  const label = useResumeStore(
    (state) => state.open?.contactLabels?.[labelKey] ?? "",
  );
  const updateOpen = useResumeStore((state) => state.updateOpen);
  // It stays while the person empties it to write another.
  const [wasSet] = useState(label !== "");
  if (!wasSet) return null;

  return (
    <Field>
      <FieldLabel htmlFor={id}>{t("shownText")}</FieldLabel>
      <Input
        id={id}
        value={label}
        maxLength={CONTACT_LABEL_MAX}
        autoComplete="off"
        onChange={(event) => {
          const next = event.target.value;
          updateOpen((resume) => withContactLabel(resume, labelKey, next));
        }}
      />
    </Field>
  );
}

export interface StoredValue {
  id: string;
  value: string;
  onChange: (value: string) => void;
}

interface StoredInputProps {
  label: string;
  address: PageTextAddress;
  /** Another input than the plain one. */
  children?: (stored: StoredValue) => ReactNode;
}

/** One stored field with its label. */
export function StoredInput(props: StoredInputProps) {
  const { address } = props;
  const id = useId();
  const value = useResumeStore((state) => {
    if (!state.open) return "";
    return O.getWithDefault(readPageLine(state.open, address), "");
  });
  const onChange = (next: string) => {
    writePageText({ address, value: next });
  };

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
