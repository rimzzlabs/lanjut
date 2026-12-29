import type { ReactNode } from "react";
import { EditorPreviewActions } from "./editor-preview-actions";
import { EditorReadiness } from "./editor-readiness/editor-readiness";
import { PaperDesk } from "./paper-desk";

interface EditorPreviewScrollProps {
  children: ReactNode;
  /** The button that opens the edit sheet, beside the floating bar. */
  edit?: ReactNode;
}

/** The desk of the résumé, with its readiness and its actions in the bar. */
export function EditorPreviewScroll(props: EditorPreviewScrollProps) {
  return (
    <PaperDesk
      edit={props.edit}
      bar={
        <>
          <EditorReadiness />
          <EditorPreviewActions />
        </>
      }
    >
      {props.children}
    </PaperDesk>
  );
}
