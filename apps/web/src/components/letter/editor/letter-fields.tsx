import { RECIPIENT_FIELDS } from "@lanjut/resume/letter/letter";
import { LETTER_LABELS } from "@lanjut/resume/letter/letter-labels";
import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { Button } from "@lanjut/ui/components/button";
import { Field, FieldGroup, FieldLabel } from "@lanjut/ui/components/field";
import {
  EnvelopeSimpleOpenIcon,
  IdentificationCardIcon,
  UserIcon,
} from "@phosphor-icons/react";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { EditorPanelSection } from "@/components/editor/editor-panel-section";
import { RECIPIENT_LABELS } from "@/components/editor/page-text/use-page-text-label";
import { RichTextField } from "@/components/editor/rich-text/rich-text-field";
import { useOpenDocument } from "@/hooks/use-open-document";
import { useOpenLetter } from "@/hooks/use-open-letter";
import { Link } from "@/i18n/navigation";
import { LETTER_START_ID } from "@/lib/letter-start";
import { editorHref } from "@/lib/routes";
import { LetterDateField } from "./letter-date-field";
import { LetterTextField } from "./letter-text-field";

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
              id={field === "name" ? LETTER_START_ID : undefined}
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
        <LetterResumeLink />
      </EditorPanelSection>
    </div>
  );
}

/** The header and the look belong to the résumé, so the person edits them there. */
function LetterResumeLink() {
  const t = useTranslations("letter.panel");
  const resumeId = useOpenLetter((letter) => letter?.resumeId);

  if (!resumeId) return null;
  return (
    <Button
      variant="outline"
      nativeButton={false}
      className="w-full"
      render={<Link href={editorHref(resumeId)} />}
    >
      {t("editResume")}
    </Button>
  );
}

function LetterBodyField() {
  const id = useId();
  const t = useTranslations("letter");
  const body = useOpenLetter((letter) => letter?.body);
  const language = useOpenLetter((letter) => letter?.language);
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
        marksPlaceholders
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
