import { useState } from "react";
import { useTranslations } from "use-intl";
import { EditorFrame } from "@/components/editor/editor-frame";
import { EditorSheet } from "@/components/editor/editor-sheet";
import { EditorUndoRedo } from "@/components/editor/editor-undo-redo";
import { PaperDesk } from "@/components/editor/paper-desk";
import { PaperStage } from "@/components/editor/paper-stage";
import {
  DocumentStageContext,
  useAddressedStage,
  useDocumentStage,
} from "@/hooks/use-document-stage";
import { useEditLock } from "@/hooks/use-edit-lock";
import { useEditorLetter } from "@/hooks/use-editor-letter";
import { useLetterId } from "@/hooks/use-letter-id";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { OpenDocumentContext } from "@/hooks/use-open-document";
import { useHydrateLetters } from "@/hooks/use-profile-letters";
import type { EditLockHooks } from "@/lib/edit-lock";
import { useLetterStore } from "@/lib/store";
import { LETTER_DOCUMENT } from "@/lib/store/letter-document";
import { reloadOpenLetter } from "@/lib/store/letter-store-windows";
import { letterPersistence } from "@/lib/store/persistence";
import { LetterBar } from "./letter-bar";
import { LetterConflictNotice } from "./letter-conflict-notice";
import { LetterNotFound } from "./letter-not-found";
import { LetterPaper } from "./letter-paper";
import { LetterSidebarContent } from "./letter-sidebar-content";

// Before this window gives the letter up, it writes what is pending. After it
// takes the letter over, it reads what the other window wrote.
const LETTER_LOCK: EditLockHooks = {
  beforeRelease: letterPersistence.flush,
  afterTake: reloadOpenLetter,
};

/** The editor of a cover letter, shown at `/letter/<id>`. */
export function LetterWorkspace() {
  const id = useLetterId();

  if (!id) return null;
  return (
    <OpenDocumentContext value={LETTER_DOCUMENT}>
      <LetterAddressedWorkspace id={id} />
    </OpenDocumentContext>
  );
}

function LetterAddressedWorkspace(props: { id: string }) {
  const stage = useAddressedStage(props.id);

  return (
    <DocumentStageContext.Provider value={stage}>
      <LetterPanels id={props.id} />
      <LetterConflictNotice />
    </DocumentStageContext.Provider>
  );
}

/** The bar with the name, the pages, and the side panel, as for a résumé. */
function LetterPanels(props: { id: string }) {
  useEditorLetter();
  useHydrateLetters();
  const lock = useEditLock("letter", props.id, LETTER_LOCK);
  const missing = useDocumentStage() === "missing";
  const isDesktop = useMediaQuery(MEDIA_XL);
  const letter = useLetterStore((state) => state.open);
  const [pages, setPages] = useState(1);

  return (
    <EditorFrame
      item="letter"
      lock={lock}
      strip={<LetterBar pages={pages} frozen={lock.frozen} />}
      missing={<LetterNotFound />}
      panel={!missing && <LetterSidebarContent />}
    >
      <PaperDesk
        bar={<EditorUndoRedo />}
        edit={isDesktop === false && <LetterEditSheet />}
      >
        <PaperStage id={letter?.id}>
          {letter && <LetterPaper letter={letter} onPages={setPages} />}
        </PaperStage>
      </PaperDesk>
    </EditorFrame>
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
