import { letterFileName } from "@lanjut/resume/letter/create-letter";
import { ArrowsClockwiseIcon, DownloadSimpleIcon } from "@phosphor-icons/react";
import { useMemo } from "react";
import { useTranslations } from "use-intl";
import {
  EditorLayoutTemplateSkeleton,
  EditorTemplateGrid,
} from "@/components/editor/editor-layout/ed-layout-template-list";
import { EditorPanelSection } from "@/components/editor/editor-panel-section";
import { EditorStylingPanel } from "@/components/editor/editor-styling/editor-styling-panel";
import { EditorTabs } from "@/components/editor/editor-tabs";
import { useLetterStore } from "@/lib/store";
import { LetterDownloadForm } from "../letter-download-form";
import { LetterThumbnail } from "../letter-thumbnail";
import { letterToPreview } from "../letter-to-preview";
import { LetterFields } from "./letter-fields";
import { LetterMatchForm } from "./letter-match-form";

/** The side panel of a letter: its text, its template, its look, and its file. */
export function LetterSidebarContent(props: { className?: string }) {
  return (
    <EditorTabs
      className={props.className}
      panels={{
        content: { body: <LetterFields /> },
        layout: {
          body: <LetterTemplates />,
          skeleton: <EditorLayoutTemplateSkeleton />,
        },
        styling: { body: <EditorStylingPanel /> },
        document: { body: <LetterDocumentPanel /> },
      }}
    />
  );
}

function LetterTemplates() {
  const letter = useLetterStore((state) => state.open);
  const preview = useMemo(
    () => (letter ? letterToPreview(letter) : null),
    [letter],
  );

  if (!preview) return <EditorLayoutTemplateSkeleton />;
  return (
    <EditorTemplateGrid
      thumbnail={(template) => (
        <LetterThumbnail letter={preview} template={template} />
      )}
    />
  );
}

function LetterDocumentPanel() {
  const t = useTranslations("letter");
  const td = useTranslations("editor.document");
  const letter = useLetterStore((state) => state.open);

  if (!letter) return null;
  const fileName = letterFileName(letter);
  return (
    <div className="flex flex-col divide-y px-4">
      <EditorPanelSection
        icon={<DownloadSimpleIcon />}
        title={td("downloadHeading")}
        description={t("panel.downloadHint")}
      >
        <LetterDownloadForm
          key={fileName}
          letter={letter}
          defaultFileName={fileName}
        />
      </EditorPanelSection>
      <EditorPanelSection
        icon={<ArrowsClockwiseIcon />}
        title={t("editor.match")}
        description={t("editor.matchHint")}
      >
        <LetterMatchForm id="letter-panel-match" />
      </EditorPanelSection>
    </div>
  );
}
