import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { Button } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { A, O } from "@mobily/ts-belt";
import { PlusIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import {
  DOCUMENT_BUTTON,
  STRIP_SHADE,
} from "@/components/editor/resume-tabs/strip-button";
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
    <Button
      variant="ghost"
      size="sm"
      disabled={props.frozen || busy}
      className={cn("ml-2", DOCUMENT_BUTTON, STRIP_SHADE)}
      onClick={() => {
        setBusy(true);
        void write(props.resumeId).finally(() => setBusy(false));
      }}
    >
      <PlusIcon aria-hidden />
      {t("add")}
    </Button>
  );
}

interface LetterMenuProps extends DocumentMenuProps {
  address: DocumentRef;
  letters: ReadonlyArray<LetterIndexEntry>;
}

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
  // It stays set while the dialog fades out, so the dialog keeps its words.
  const [target, setTarget] = useState({ id: "", resumeId: "", title: "" });

  return (
    <>
      <DocumentMenuList
        {...props}
        current={current}
        onRename={() => setRenaming(true)}
        onDelete={(letter) => {
          const { id, resumeId } = letter;
          setTarget({ id, resumeId, title: nameOf(letter) });
          setAsking(true);
        }}
      />
      {current && (
        <PlatformResumeActionRename
          key={`${current.id} ${current.title}`}
          item="letter"
          resume={current}
          onRename={renameLetter}
          open={renaming}
          onOpenChange={setRenaming}
        />
      )}
      <PlatformResumeActionDelete
        resume={target}
        deleteWithUndo={deleteLetterWithUndo}
        onConfirm={(remove) => void deleteLetter(target, remove)}
        open={asking}
        onOpenChange={setAsking}
      />
    </>
  );
}
