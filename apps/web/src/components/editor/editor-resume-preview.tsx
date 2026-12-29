import { useResumeStore } from "@/lib/store";
import { EditorPaper } from "./editor-paper";
import { PaperStage } from "./paper-stage";

/**
 * The paper preview, driven by the open résumé in the store. `EditorPanels`
 * owns loading the document (`useEditorResume`), so this only reads `open`, and
 * `EditorPaper` draws it.
 */
export function EditorResumePreview() {
  const open = useResumeStore((state) => state.open);

  return (
    <PaperStage id={open?.id}>
      {open && <EditorPaper resume={open} />}
    </PaperStage>
  );
}
