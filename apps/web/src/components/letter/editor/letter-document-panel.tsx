import { letterFileName } from "@lanjut/resume/letter/create-letter";
import { Field, FieldLabel } from "@lanjut/ui/components/field";
import {
  ToggleGroup,
  ToggleGroupItem,
} from "@lanjut/ui/components/toggle-group";
import { A, O, pipe, S } from "@mobily/ts-belt";
import { DownloadSimpleIcon } from "@phosphor-icons/react";
import { useId, useState } from "react";
import { useTranslations } from "use-intl";
import { EditorDocumentDownload } from "@/components/editor/editor-document-download";
import { EditorPanelSection } from "@/components/editor/editor-panel-section";
import { useOpenLetter } from "@/hooks/use-open-letter";
import { LetterDownloadForm } from "../letter-download-form";
import { LetterPairDownloadForm } from "../letter-pair-download-form";

const CHOICES = ["letter", "resume", "both"] as const;

type DownloadChoice = (typeof CHOICES)[number];

/** Downloads the letter, its résumé, or both as two files. */
export function LetterDocumentPanel() {
  const t = useTranslations("letter.panel");
  const td = useTranslations("editor.document");
  const [choice, setChoice] = useState<DownloadChoice>("letter");

  return (
    <div className="flex flex-col divide-y px-4">
      <EditorPanelSection
        icon={<DownloadSimpleIcon />}
        title={td("downloadHeading")}
        description={t("downloadHint")}
      >
        <DownloadChoiceField value={choice} onChange={setChoice} />
        <ChosenDownload choice={choice} />
      </EditorPanelSection>
    </div>
  );
}

function DownloadChoiceField(props: {
  value: DownloadChoice;
  onChange: (value: DownloadChoice) => void;
}) {
  const id = useId();
  const t = useTranslations("letter.panel");

  return (
    <Field>
      <FieldLabel id={id}>{t("what")}</FieldLabel>
      <ToggleGroup
        aria-labelledby={id}
        variant="outline"
        spacing={0}
        className="w-full"
        value={[props.value]}
        onValueChange={(next) => {
          pipe(
            next,
            A.head,
            O.filter(S.isNotEmpty),
            O.tap((value) => props.onChange(value as DownloadChoice)),
          );
        }}
      >
        {CHOICES.map((choice) => (
          <ToggleGroupItem key={choice} value={choice} className="flex-1">
            {t(`download.${choice}`)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
    </Field>
  );
}

function ChosenDownload(props: { choice: DownloadChoice }) {
  const letter = useOpenLetter((open) => open);

  if (!letter) return null;
  if (props.choice === "resume") return <EditorDocumentDownload />;
  if (props.choice === "both")
    return <LetterPairDownloadForm letter={letter} />;
  const fileName = letterFileName(letter);
  return (
    <LetterDownloadForm
      key={fileName}
      letter={letter}
      defaultFileName={fileName}
    />
  );
}
