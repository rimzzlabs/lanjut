import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { Button } from "@lanjut/ui/components/button";
import { A, O } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { PlatformResumeActionDelete } from "@/components/platform/platform-resume-action-delete";
import { PlatformResumeActionRename } from "@/components/platform/platform-resume-action-rename";
import { useDeleteLetter } from "@/hooks/use-delete-letter";
import { useEditorAddress } from "@/hooks/use-editor-id";
import { useLetterActions } from "@/hooks/use-letter-actions";
import { useLetterName } from "@/hooks/use-letter-name";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import type { DocumentRef } from "@/lib/routes";
import { useLetterStore, useResumeStore } from "@/lib/store";
import { deleteLetterWithUndo } from "../delete-letter";
import {
  DOCUMENT_BUTTON,
  DocumentControl,
  DocumentLabel,
} from "./document-control";
import { DocumentMenuList } from "./document-menu-list";

interface DocumentMenuProps {
  /** Another window edits the résumé, so nothing here may change it. */
  frozen: boolean;
}

/**
 * The way between a résumé and its cover letters, at the end of the tabs. It
 * says nothing until the letters are read, so no name shows and then goes.
 */
export function DocumentMenu(props: DocumentMenuProps) {
  const address = useEditorAddress();
  const letters = useResumeLetters(address?.id);
  const missing = useResumeStore((state) => state.openStatus === "missing");
  const status = useLetterStore((state) => state.indexStatus);
  const unreadable = useLetterStore((state) => state.unreadableCount);
  const known = status === "ready" || status === "error";
  const hasNote = status === "error" || unreadable > 0;

  if (!address || missing || !known) return null;
  if (A.isEmpty(letters) && !address.letterId && !hasNote) {
    return <AddLetterButton resumeId={address.id} frozen={props.frozen} />;
  }
  return (
    <LetterMenu address={address} letters={letters} frozen={props.frozen} />
  );
}

/** The first letter needs no menu: one click makes it and opens it. */
function AddLetterButton(props: { resumeId: string; frozen: boolean }) {
  const t = useTranslations("letter.menu");
  const { write } = useLetterActions();
  const [busy, setBusy] = useState(false);

  return (
    <DocumentControl>
      <Button
        variant="ghost"
        size="sm"
        disabled={props.frozen || busy}
        className={DOCUMENT_BUTTON}
        onClick={() => {
          setBusy(true);
          void write(props.resumeId).finally(() => setBusy(false));
        }}
      >
        <DocumentLabel kind="letter" name={t("add")} />
      </Button>
    </DocumentControl>
  );
}

interface LetterMenuProps extends DocumentMenuProps {
  address: DocumentRef;
  letters: ReadonlyArray<LetterIndexEntry>;
}

/** The letter that a dialog is about. A new round starts its form fresh. */
const NO_TARGET = {
  letter: { id: "", resumeId: "", title: "" },
  name: "",
  round: 0,
};

function LetterMenu(props: LetterMenuProps) {
  const { address, letters } = props;
  const nameOf = useLetterName();
  const renameLetter = useLetterStore((state) => state.renameLetter);
  const deleteLetter = useDeleteLetter();
  const current = O.toUndefined(
    A.find(letters, (letter) => letter.id === address.letterId),
  );
  const [renaming, setRenaming] = useState(false);
  const [asking, setAsking] = useState(false);
  // It stays while a dialog fades out, so the dialog keeps its words.
  const [target, setTarget] = useState(NO_TARGET);

  function aim(letter: LetterIndexEntry) {
    setTarget((last) => ({
      letter,
      name: nameOf(letter),
      round: last.round + 1,
    }));
  }

  return (
    <>
      <DocumentMenuList
        {...props}
        current={current}
        onRename={(letter) => {
          aim(letter);
          setRenaming(true);
        }}
        onDelete={(letter) => {
          aim(letter);
          setAsking(true);
        }}
      />
      <PlatformResumeActionRename
        key={target.round}
        item="letter"
        resume={target.letter}
        onRename={renameLetter}
        open={renaming}
        onOpenChange={setRenaming}
      />
      <PlatformResumeActionDelete
        resume={{ id: target.letter.id, title: target.name }}
        deleteWithUndo={deleteLetterWithUndo}
        onConfirm={(remove) => void deleteLetter(target.letter, remove)}
        open={asking}
        onOpenChange={setAsking}
      />
    </>
  );
}
