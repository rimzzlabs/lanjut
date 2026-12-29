import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from "@lanjut/ui/components/resizable";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { EditLockFrame } from "@/components/shared/edit-lock-frame";
import { useDocumentStage } from "@/hooks/use-document-stage";
import type { useEditLock } from "@/hooks/use-edit-lock";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { useEditorResume } from "@/hooks/use-editor-resume";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { EditorCodeWorkspace } from "./editor-code/editor-code-workspace";
import { EditorDocumentHold } from "./editor-document-hold";
import { EditorPreviewScroll } from "./editor-preview-scroll";
import { EditorResumeNotFound } from "./editor-resume-not-found";
import { EditorSheet } from "./editor-sheet";
import { EditorSidebar } from "./editor-sidebar";
import { EditorSidebarContent } from "./editor-sidebar-content";
import { EditorUndoShortcuts } from "./editor-undo-shortcuts";
import { ResumeTabStrip } from "./resume-tabs/resume-tab-strip";

interface EditorPanelsProps {
  lock: ReturnType<typeof useEditLock>;
  children: ReactNode;
}

/**
 * The tabs above the document, and the side panel beside both. The document
 * column keeps its place in the tree in every state, so the tabs keep their
 * scroll position and focus when the mode changes. Below xl there is no panel
 * to drag, and the resizable group would block pinch zoom there.
 */
export function EditorPanels(props: EditorPanelsProps) {
  const { lock, children } = props;
  useEditorResume();
  const stage = useDocumentStage();
  const missing = stage === "missing";
  const isDesktop = useMediaQuery(MEDIA_XL);
  const mode = useEditorMode();
  // No résumé, nothing to edit: the side panel, the edit sheet, and the undo
  // keys stay out.
  const forms = mode === "form" && !missing;

  const column = (
    <div className="grid h-full min-w-0 grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)]">
      <ResumeTabStrip
        surface={missing || forms ? "desk" : "toolbar"}
        frozen={lock.frozen}
      />
      <EditLockFrame
        item="resume"
        frozen={lock.frozen}
        taking={lock.taking}
        onTakeOver={lock.takeOver}
        centered
        className="h-full min-h-0"
      >
        {missing && (
          <div className="grid h-full place-items-center bg-muted p-6">
            <EditorResumeNotFound />
          </div>
        )}
        {!missing && (
          <EditorDocumentHold>
            {forms && (
              <EditorPreviewScroll
                edit={isDesktop === false && <EditorEditSheet />}
              >
                {children}
              </EditorPreviewScroll>
            )}
            {!forms && <EditorCodeWorkspace>{children}</EditorCodeWorkspace>}
          </EditorDocumentHold>
        )}
      </EditLockFrame>
    </div>
  );

  // overflow-clip, not hidden: a hidden box can still be scrolled by code, and
  // a tour's scrollIntoView would shift the whole editor out of place.
  return (
    <div className="h-full min-h-0 overflow-clip">
      {stage === "ready" && <EditorUndoShortcuts />}
      {!isDesktop && column}
      {isDesktop && (
        <ResizablePanelGroup style={{ overflow: "clip" }}>
          <ResizablePanel
            id="editor-document"
            minSize="40%"
            style={{ overflow: "clip" }}
          >
            {column}
          </ResizablePanel>
          {forms && <ResizableHandle withHandle />}
          {forms && (
            <EditorSidebar frozen={lock.frozen}>
              <EditorSidebarContent />
            </EditorSidebar>
          )}
        </ResizablePanelGroup>
      )}
    </div>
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
