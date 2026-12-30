import { useTranslations } from "use-intl";
import { LetterNotFound } from "@/components/letter/editor/letter-not-found";
import { useDocumentStage } from "@/hooks/use-document-stage";
import type { useEditLock } from "@/hooks/use-edit-lock";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { useOpenDocument } from "@/hooks/use-open-document";
import { useResumeStore } from "@/lib/store";
import { EditorCodeWorkspace } from "./editor-code/editor-code-workspace";
import { EditorFrame } from "./editor-frame";
import { EditorPreviewScroll } from "./editor-preview-scroll";
import { EditorResumeNotFound } from "./editor-resume-not-found";
import { EditorSheet } from "./editor-sheet";
import { EditorSidebarContent } from "./editor-sidebar-content";
import { ResumeTabStrip } from "./resume-tabs/resume-tab-strip";

interface EditorPanelsProps {
  resumeId: string;
  lock: ReturnType<typeof useEditLock>;
}

/**
 * The tabs, the document under them, and its side panel. One frame holds the
 * résumé and its cover letters: the strip, the desk, and the panel stay
 * mounted when the person goes from one to the other, and only what they hold
 * changes. A letter has no code, so it always shows with its panel.
 */
export function EditorPanels(props: EditorPanelsProps) {
  const { lock, resumeId } = props;
  const { kind } = useOpenDocument();
  const inCode = useEditorMode() === "code" && kind === "resume";
  const missing = useDocumentStage() === "missing";

  return (
    <EditorFrame
      lock={lock}
      strip={
        <ResumeTabStrip
          surface={inCode && !missing ? "toolbar" : "desk"}
          frozen={lock.frozen}
        />
      }
      missing={<EditorMissing resumeId={resumeId} />}
      panel={!missing && !inCode && <EditorSidebarContent />}
    >
      {inCode && <EditorCodeWorkspace />}
      {!inCode && <EditorPaperView />}
    </EditorFrame>
  );
}

function EditorMissing(props: { resumeId: string }) {
  const noResume = useResumeStore((state) => state.openStatus === "missing");
  if (noResume) return <EditorResumeNotFound />;
  return <LetterNotFound resumeId={props.resumeId} />;
}

function EditorPaperView() {
  const isDesktop = useMediaQuery(MEDIA_XL);

  return (
    <EditorPreviewScroll edit={isDesktop === false && <EditorEditSheet />} />
  );
}

function EditorEditSheet() {
  const isLetter = useOpenDocument().kind === "letter";
  const t = useTranslations("editor.chrome");
  const tl = useTranslations("letter.editor");

  return (
    <EditorSheet
      title={isLetter ? tl("title") : t("editorTitle")}
      description={isLetter ? tl("description") : t("editorDescription")}
    >
      {/* The tabs start 8px below the close button: beside it, a narrow
          phone has no room for all four. */}
      <EditorSidebarContent className="pt-14" />
    </EditorSheet>
  );
}
