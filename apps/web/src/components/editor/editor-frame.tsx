import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from "@lanjut/ui/components/resizable";
import type { ReactNode } from "react";
import { EditLockFrame } from "@/components/shared/edit-lock-frame";
import { useDocumentStage } from "@/hooks/use-document-stage";
import type { useEditLock } from "@/hooks/use-edit-lock";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { EditorDocumentHold } from "./editor-document-hold";
import { EditorSidebar } from "./editor-sidebar";
import { EditorUndoShortcuts } from "./editor-undo-shortcuts";

interface EditorFrameProps {
  lock: ReturnType<typeof useEditLock>;
  /** The strip above the document. It works while the document is frozen. */
  strip: ReactNode;
  /** Stands in for a document that is not on this device. */
  missing: ReactNode;
  /** The side panel, from xl. Left out when the document has no panel now. */
  panel?: ReactNode;
  /** A document is on screen that the undo keys can change. */
  editing: boolean;
  children: ReactNode;
}

/**
 * The strip above the document, and the side panel beside both. The document
 * column keeps its place in the tree in every state, so the strip keeps its
 * scroll position and focus when the panel comes or goes. Below xl there is no
 * panel to drag, and the resizable group would block pinch zoom there.
 */
export function EditorFrame(props: EditorFrameProps) {
  const { lock } = props;
  const stage = useDocumentStage();
  const isDesktop = useMediaQuery(MEDIA_XL);
  const missing = stage === "missing";

  const column = (
    <div className="grid h-full min-w-0 grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)]">
      {props.strip}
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
            {props.missing}
          </div>
        )}
        {!missing && <EditorDocumentHold>{props.children}</EditorDocumentHold>}
      </EditLockFrame>
    </div>
  );

  // overflow-clip, not hidden: a hidden box can still be scrolled by code, and
  // a tour's scrollIntoView would shift the whole editor out of place.
  return (
    <div className="h-full min-h-0 overflow-clip">
      {stage === "ready" && props.editing && <EditorUndoShortcuts />}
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
          {props.panel && <ResizableHandle withHandle />}
          {props.panel && (
            <EditorSidebar frozen={lock.frozen}>{props.panel}</EditorSidebar>
          )}
        </ResizablePanelGroup>
      )}
    </div>
  );
}
