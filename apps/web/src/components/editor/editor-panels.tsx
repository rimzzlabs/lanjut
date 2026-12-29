import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useDocumentStage } from "@/hooks/use-document-stage";
import type { useEditLock } from "@/hooks/use-edit-lock";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { useEditorResume } from "@/hooks/use-editor-resume";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { EditorCodeWorkspace } from "./editor-code/editor-code-workspace";
import { EditorFrame } from "./editor-frame";
import { EditorPreviewScroll } from "./editor-preview-scroll";
import { EditorResumeNotFound } from "./editor-resume-not-found";
import { EditorSheet } from "./editor-sheet";
import { EditorSidebarContent } from "./editor-sidebar-content";
import { ResumeTabStrip } from "./resume-tabs/resume-tab-strip";

interface EditorPanelsProps {
  lock: ReturnType<typeof useEditLock>;
  children: ReactNode;
}

/** The tabs, the pages or the code of the résumé, and its side panel. */
export function EditorPanels(props: EditorPanelsProps) {
  const { lock, children } = props;
  useEditorResume();
  const missing = useDocumentStage() === "missing";
  const isDesktop = useMediaQuery(MEDIA_XL);
  const mode = useEditorMode();
  // No résumé, nothing to edit: the side panel, the edit sheet, and the undo
  // keys stay out.
  const forms = mode === "form" && !missing;

  return (
    <EditorFrame
      item="resume"
      lock={lock}
      strip={
        <ResumeTabStrip
          surface={missing || forms ? "desk" : "toolbar"}
          frozen={lock.frozen}
        />
      }
      missing={<EditorResumeNotFound />}
      panel={forms && <EditorSidebarContent />}
    >
      {forms && (
        <EditorPreviewScroll edit={isDesktop === false && <EditorEditSheet />}>
          {children}
        </EditorPreviewScroll>
      )}
      {!forms && <EditorCodeWorkspace>{children}</EditorCodeWorkspace>}
    </EditorFrame>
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
