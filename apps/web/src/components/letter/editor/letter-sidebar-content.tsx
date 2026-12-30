import { EditorTabs } from "@/components/editor/editor-tabs";
import { LetterDocumentPanel } from "./letter-document-panel";
import { LetterFields } from "./letter-fields";

/** The side panel of a letter: its text and its file. The look is the résumé's. */
export function LetterSidebarContent(props: { className?: string }) {
  return (
    <EditorTabs
      className={props.className}
      panels={{
        content: { body: <LetterFields /> },
        document: { body: <LetterDocumentPanel /> },
      }}
    />
  );
}
