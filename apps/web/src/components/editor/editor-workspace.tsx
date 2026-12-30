import {
  DocumentStageContext,
  useAddressedStage,
} from "@/hooks/use-document-stage";
import { useEditLock } from "@/hooks/use-edit-lock";
import { useEditorAddress } from "@/hooks/use-editor-id";
import { useEditorResume } from "@/hooks/use-editor-resume";
import { useLetterStart } from "@/hooks/use-letter-start";
import { useLettersLanding } from "@/hooks/use-letters-landing";
import { OpenDocumentContext } from "@/hooks/use-open-document";
import type { EditLockHooks } from "@/lib/edit-lock";
import type { DocumentRef } from "@/lib/routes";
import { useResumeStore } from "@/lib/store";
import { LETTER_DOCUMENT } from "@/lib/store/letter-document";
import { reloadLetterOf } from "@/lib/store/letter-store-windows";
import { flushOpenDocuments } from "@/lib/store/persistence";
import { RESUME_DOCUMENT } from "@/lib/store/resume-document";
import { reloadOpenResume } from "@/lib/store/resume-store-windows";
import { EditorConflictNotice } from "./editor-conflict-notice";
import { EditorOpenLetter } from "./editor-open-letter";
import { EditorPanels } from "./editor-panels";

// The lock of a résumé covers its letters. Before this window gives them up, it
// writes what is pending. After it takes them over, it reads what the other
// window wrote.
const RESUME_LOCK: EditLockHooks = {
  beforeRelease: flushOpenDocuments,
  async afterTake() {
    const resumeId = useResumeStore.getState().open?.id;
    await reloadOpenResume();
    if (resumeId) await reloadLetterOf(resumeId);
  },
};

/** The editor, shown at `/workspace/<id>` and at the letters under it. */
export function EditorWorkspace() {
  const address = useEditorAddress();

  if (!address) return null;
  return <EditorLockedWorkspace address={address} />;
}

/**
 * One window edits a résumé at a time: another window that opens it is frozen.
 * `EditorPanels` freezes the document and the side panel, never the tabs, so
 * the person can always go to another résumé. The editor stays mounted when the
 * address moves to another one or to a letter, and the lock follows the id.
 */
function EditorLockedWorkspace(props: { address: DocumentRef }) {
  const { address } = props;
  useEditorResume();
  const lock = useEditLock("resume", address.id, RESUME_LOCK);
  const { stage, kind } = useAddressedStage(address);
  useLettersLanding(address);
  useLetterStart(address.letterId, stage === "ready");

  return (
    <OpenDocumentContext
      value={kind === "letter" ? LETTER_DOCUMENT : RESUME_DOCUMENT}
    >
      <DocumentStageContext value={stage}>
        {address.letterId && (
          <EditorOpenLetter id={address.letterId} resumeId={address.id} />
        )}
        <EditorPanels resumeId={address.id} lock={lock} />
        <EditorConflictNotice />
      </DocumentStageContext>
    </OpenDocumentContext>
  );
}
