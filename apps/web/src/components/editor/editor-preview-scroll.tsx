import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import type { ReactNode } from "react";
import { EditorDock, EditorFloatingBar } from "./editor-floating-bar";
import { EditorPreviewActions } from "./editor-preview-actions";
import { EditorReadiness } from "./editor-readiness/editor-readiness";

interface EditorPreviewScrollProps {
  children: ReactNode;
  /** The button that opens the edit sheet, beside the floating bar. */
  edit?: ReactNode;
}

/**
 * The paper on its desk, under a floating bar that stays in place while the
 * pages scroll. The desk's bottom padding clears the bar. The band above the
 * scroll box keeps the desk's color under the active tab, so the paper never
 * scrolls up against it.
 */
export function EditorPreviewScroll(props: EditorPreviewScrollProps) {
  return (
    <div id="tour-editor-preview" className="relative h-full bg-muted pt-2">
      <ScrollArea className="h-full">
        <div data-paper-desk className="min-h-screen bg-muted px-6 pt-8 pb-24">
          {props.children}
        </div>
      </ScrollArea>
      <EditorDock>
        <EditorFloatingBar>
          <EditorReadiness />
          <EditorPreviewActions />
        </EditorFloatingBar>
        {props.edit}
      </EditorDock>
    </div>
  );
}
