import { useTranslations } from "use-intl";
import { LetterNotFound } from "@/components/letter/editor/letter-not-found";
import { LetterSidebarContent } from "@/components/letter/editor/letter-sidebar-content";
import { LetterView } from "@/components/letter/editor/letter-view";
import { LetterList } from "@/components/letter/letter-list";
import { useDocumentStage } from "@/hooks/use-document-stage";
import type { useEditLock } from "@/hooks/use-edit-lock";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import type { DocumentRef } from "@/lib/routes";
import { useResumeStore } from "@/lib/store";
import { EditorCodeWorkspace } from "./editor-code/editor-code-workspace";
import { EditorFrame } from "./editor-frame";
import { EditorPageContent } from "./editor-page";
import { EditorPreviewScroll } from "./editor-preview-scroll";
import { EditorResumeNotFound } from "./editor-resume-not-found";
import { EditorSheet } from "./editor-sheet";
import { EditorSidebarContent } from "./editor-sidebar-content";
import { ResumeTabStrip } from "./resume-tabs/resume-tab-strip";

interface EditorPanelsProps {
  address: DocumentRef;
  lock: ReturnType<typeof useEditLock>;
}

/** The part of the editor that the address and the mode pick. */
type EditorPart = "forms" | "code" | "letter" | "letters";

function usePart(address: DocumentRef): EditorPart {
  const mode = useEditorMode();
  if (address.letterId) return "letter";
  if (address.letters) return "letters";
  return mode === "code" ? "code" : "forms";
}

/**
 * The tabs, the document under them, and its side panel. One frame holds the
 * résumé and its cover letters, so the tabs stay when the person goes from one
 * to the other.
 */
export function EditorPanels(props: EditorPanelsProps) {
  const { address, lock } = props;
  const part = usePart(address);
  const missing = useDocumentStage() === "missing";
  const isToolbar = !missing && (part === "code" || part === "letter");

  return (
    <EditorFrame
      lock={lock}
      editing={part !== "letters"}
      strip={
        <ResumeTabStrip
          surface={isToolbar ? "toolbar" : "desk"}
          frozen={lock.frozen}
        />
      }
      missing={<EditorPartMissing resumeId={address.id} />}
      panel={!missing && hasPanel(part) && <EditorPartPanel part={part} />}
    >
      <EditorPartView part={part} resumeId={address.id} />
    </EditorFrame>
  );
}

function EditorPartMissing(props: { resumeId: string }) {
  const noResume = useResumeStore((state) => state.openStatus === "missing");
  if (noResume) return <EditorResumeNotFound />;
  return <LetterNotFound resumeId={props.resumeId} />;
}

/** The code and the list of letters take the whole width. */
function hasPanel(part: EditorPart): boolean {
  return part === "forms" || part === "letter";
}

function EditorPartPanel(props: { part: EditorPart }) {
  if (props.part === "letter") return <LetterSidebarContent />;
  return <EditorSidebarContent />;
}

function EditorPartView(props: { part: EditorPart; resumeId: string }) {
  const { part, resumeId } = props;
  const isDesktop = useMediaQuery(MEDIA_XL);
  const withSheet = isDesktop === false;

  if (part === "letters") {
    return <LetterList key={resumeId} resumeId={resumeId} />;
  }
  if (part === "letter") {
    return <LetterView edit={withSheet && <LetterEditSheet />} />;
  }
  if (part === "code") {
    return (
      <EditorCodeWorkspace>
        <EditorPageContent />
      </EditorCodeWorkspace>
    );
  }
  return (
    <EditorPreviewScroll edit={withSheet && <EditorEditSheet />}>
      <EditorPageContent />
    </EditorPreviewScroll>
  );
}

function EditorEditSheet() {
  const t = useTranslations("editor.chrome");

  return (
    <EditorSheet title={t("editorTitle")} description={t("editorDescription")}>
      {/* The tabs start 8px below the close button: beside it, a narrow
          phone has no room for all four. */}
      <EditorSidebarContent className="pt-14" />
    </EditorSheet>
  );
}

function LetterEditSheet() {
  const t = useTranslations("letter.editor");

  return (
    <EditorSheet title={t("title")} description={t("description")}>
      <LetterSidebarContent className="pt-14" />
    </EditorSheet>
  );
}
