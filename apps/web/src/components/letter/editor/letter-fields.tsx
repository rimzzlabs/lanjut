import { RECIPIENT_FIELDS } from "@lanjut/resume/letter/letter";
import { LETTER_LABELS } from "@lanjut/resume/letter/letter-labels";
import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { Field, FieldGroup, FieldLabel } from "@lanjut/ui/components/field";
import {
  EnvelopeSimpleOpenIcon,
  IdentificationCardIcon,
  UserIcon,
} from "@phosphor-icons/react";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { EditorPanelSection } from "@/components/editor/editor-panel-section";
import { EditorSectionPersonalPhoto } from "@/components/editor/editor-sections/ed-section-personal/ed-section-personal-photo";
import { labelsOfLinks } from "@/components/editor/editor-sections/resume-form-adapter-profile";
import { RECIPIENT_LABELS } from "@/components/editor/page-text/use-page-text-label";
import { RichTextField } from "@/components/editor/rich-text/rich-text-field";
import { HeaderLinksField } from "@/components/shared/header-links-field";
import { PhoneNumberInput } from "@/components/shared/phone-number-input";
import { useOpenDocument } from "@/hooks/use-open-document";
import { useLetterStore } from "@/lib/store";
import { LetterDateField } from "./letter-date-field";
import { LetterTextField, useLetterText } from "./letter-text-field";

/** Every text of the letter as a labelled input, in the order of the page. */
export function LetterFields() {
  const t = useTranslations("letter.panel");
  const tf = useTranslations("letter.fields");

  return (
    <div className="flex flex-col divide-y px-4">
      <EditorPanelSection
        icon={<UserIcon />}
        title={t("to")}
        description={t("toHint")}
      >
        <FieldGroup className="gap-4">
          <LetterDateField />
          {RECIPIENT_FIELDS.map((field) => (
            <LetterTextField
              key={field}
              address={{ kind: "recipient", field }}
              label={tf(RECIPIENT_LABELS[field])}
            />
          ))}
        </FieldGroup>
      </EditorPanelSection>

      <EditorPanelSection
        icon={<EnvelopeSimpleOpenIcon />}
        title={t("letter")}
        description={t("letterHint")}
      >
        <FieldGroup className="gap-4">
          <LetterTextField
            address={{ kind: "letter", field: "subject" }}
            label={tf("subject")}
            description={t("optional")}
          />
          <LetterTextField
            address={{ kind: "letter", field: "greeting" }}
            label={tf("greeting")}
          />
          <LetterBodyField />
          <LetterTextField
            address={{ kind: "letter", field: "closing" }}
            label={tf("closing")}
          />
          <LetterTextField
            address={{ kind: "letter", field: "signature" }}
            label={tf("signature")}
          />
        </FieldGroup>
      </EditorPanelSection>

      <EditorPanelSection
        icon={<IdentificationCardIcon />}
        title={t("from")}
        description={t("fromHint")}
      >
        <LetterHeaderFields />
      </EditorPanelSection>
    </div>
  );
}

function LetterBodyField() {
  const id = useId();
  const t = useTranslations("letter");
  const body = useLetterStore((state) => state.open?.body);
  const language = useLetterStore((state) => state.open?.language);
  const { writeText } = useOpenDocument();

  if (!body || !language) return null;
  return (
    <Field aria-labelledby={`${id}-label`} aria-describedby={`${id}-ideas`}>
      <FieldLabel id={`${id}-label`} htmlFor={id}>
        {t("fields.body")}
      </FieldLabel>
      <RichTextField
        id={id}
        value={body}
        features={PROSE_FEATURES}
        onChange={(value) =>
          writeText({ address: { kind: "letter", field: "body" }, value })
        }
      />
      <div id={`${id}-ideas`} className="text-sm text-muted-foreground">
        <p>{t("panel.ideas")}</p>
        <ul className="list-disc pl-4">
          {LETTER_LABELS[language].hints.map((hint) => (
            <li key={hint}>{hint}</li>
          ))}
        </ul>
      </div>
    </Field>
  );
}

function LetterHeaderFields() {
  const t = useTranslations("editor.personal");
  const { update } = useOpenDocument();
  const links = useLetterStore((state) => state.open?.header.links);
  const phoneId = useId();
  const [phone, setPhone] = useLetterText({ kind: "header", field: "phone" });

  return (
    <FieldGroup className="gap-4">
      <EditorSectionPersonalPhoto />
      <div className="grid grid-cols-2 gap-3">
        <LetterTextField
          address={{ kind: "header", field: "firstName" }}
          label={t("firstName")}
        />
        <LetterTextField
          address={{ kind: "header", field: "lastName" }}
          label={t("lastName")}
        />
      </div>
      <LetterTextField
        address={{ kind: "header", field: "jobTitle" }}
        label={t("jobTitle")}
      />
      <LetterTextField
        address={{ kind: "header", field: "email" }}
        label={t("email")}
      />
      <Field>
        <FieldLabel htmlFor={phoneId}>{t("phone")}</FieldLabel>
        <PhoneNumberInput id={phoneId} value={phone} onChange={setPhone} />
      </Field>
      <div className="grid grid-cols-2 gap-3">
        <LetterTextField
          address={{ kind: "header", field: "city" }}
          label={t("cityState")}
        />
        <LetterTextField
          address={{ kind: "header", field: "country" }}
          label={t("country")}
        />
      </div>
      <HeaderLinksField
        value={links ?? []}
        onChange={(next) =>
          update((document) => ({
            ...document,
            contactLabels: labelsOfLinks(document.contactLabels, next),
            header: { ...document.header, links: next },
          }))
        }
      />
    </FieldGroup>
  );
}
