import { type ReactNode, useState } from "react";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { TourAutostartEditor } from "../tour/tour-autostart-editor";
import { EditorBarStatus } from "./editor-bar-status";
import { OpenLetterPaper, OpenResumePaper } from "./editor-open-paper";
import { EditorPreviewActions } from "./editor-preview-actions";
import { PaperDesk } from "./paper-desk";
import { PaperStage } from "./paper-stage";

interface EditorPreviewScrollProps {
  /** The button that opens the edit sheet, beside the floating bar. */
  edit?: ReactNode;
}

/**
 * The desk of the résumé and of its letters. One desk serves both, so the
 * scroll box, the paper, and the bar keep their places when the person goes
 * from one to the other.
 */
export function EditorPreviewScroll(props: EditorPreviewScrollProps) {
  const { kind } = useOpenDocument();
  const openId = useOpenState((state) => state.open?.id);
  const [pages, setPages] = useState(1);

  return (
    <PaperDesk
      edit={props.edit}
      bar={
        <>
          <EditorBarStatus letterPages={pages} />
          <EditorPreviewActions />
        </>
      }
    >
      <PaperStage id={openId}>
        {kind === "letter" && <OpenLetterPaper onPages={setPages} />}
        {kind === "resume" && <OpenResumePaper />}
      </PaperStage>
      {kind === "resume" && <TourAutostartEditor />}
    </PaperDesk>
  );
}
