import { type ReactNode, useState } from "react";
import { EditorUndoRedo } from "@/components/editor/editor-undo-redo";
import { PaperDesk } from "@/components/editor/paper-desk";
import { PaperStage } from "@/components/editor/paper-stage";
import { useOpenLetter } from "@/hooks/use-open-letter";
import { LetterBar } from "./letter-bar";
import { LetterPaper } from "./letter-paper";

interface LetterViewProps {
  /** The button that opens the edit sheet, beside the floating bar. */
  edit?: ReactNode;
}

/** One cover letter of the open résumé: its bar, and its pages. */
export function LetterView(props: LetterViewProps) {
  const letter = useOpenLetter((open) => open);
  const [pages, setPages] = useState(1);

  return (
    <div className="grid h-full grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)]">
      <LetterBar pages={pages} />
      <div className="min-h-0">
        <PaperDesk bar={<EditorUndoRedo />} edit={props.edit}>
          <PaperStage id={letter?.id}>
            {letter && <LetterPaper letter={letter} onPages={setPages} />}
          </PaperStage>
        </PaperDesk>
      </div>
    </div>
  );
}
