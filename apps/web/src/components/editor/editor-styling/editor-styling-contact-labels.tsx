import {
  EMAIL_LABEL_KEY,
  usableContactLabels,
} from "@lanjut/resume/contact-labels";
import { headerLinks } from "@lanjut/resume/header-links";
import type { Field, Header } from "@lanjut/resume/types";
import { FieldDescription } from "@lanjut/ui/components/field";
import { A, D, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { EmailText } from "@/components/shared/email-text";
import { useLinkPlatformName } from "@/hooks/use-link-platform-name";
import { useResumeStore } from "@/lib/store";
import { EditorStylingContactLabel } from "./editor-styling-contact-label";
import { EditorStylingContactLabelsWarning } from "./editor-styling-contact-labels-warning";

function plainValue(field: Field | undefined): string {
  if (field?.kind !== "plain") return "";
  return S.trim(field.value);
}

interface LabelRow {
  /** The label's key: `email` or a link's id. */
  key: string;
  name: string;
  address: string;
}

function useLabelRows(header: Header): ReadonlyArray<LabelRow> {
  const t = useTranslations("editor.styling");
  const platformName = useLinkPlatformName();
  const email = plainValue(header.fields.email);
  const emailRows: ReadonlyArray<LabelRow> = S.isEmpty(email)
    ? []
    : [{ key: EMAIL_LABEL_KEY, name: t("labelEmail"), address: email }];
  return A.concat(
    emailRows,
    A.map(headerLinks(header), (link) => ({
      key: link.id,
      name: platformName(link.platform),
      address: S.trim(link.url),
    })),
  );
}

/** A label input for the email and for each link that holds an address. */
export function EditorStylingContactLabels() {
  const header = useResumeStore((state) => state.open?.header);
  if (header === undefined) return null;
  return <EditorStylingContactLabelList header={header} />;
}

function EditorStylingContactLabelList(props: { header: Header }) {
  const labels = useResumeStore((state) => state.open?.contactLabels);
  const t = useTranslations("editor.styling");
  const rows = useLabelRows(props.header);

  if (A.isEmpty(rows)) {
    return (
      <FieldDescription>
        <EmailText text={t("contactLabelsEmpty")} />
      </FieldDescription>
    );
  }

  const shown = usableContactLabels(labels, props.header);

  return (
    <>
      {rows.map((row) => (
        <EditorStylingContactLabel
          key={row.key}
          labelKey={row.key}
          name={row.name}
          address={row.address}
          label={labels?.[row.key] ?? ""}
        />
      ))}
      {!D.isEmpty(shown) && (
        <EditorStylingContactLabelsWarning
          email={shown[EMAIL_LABEL_KEY] !== undefined}
        />
      )}
    </>
  );
}
