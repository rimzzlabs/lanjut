import { Alert, AlertDescription } from "@lanjut/ui/components/alert";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPanel,
  AlertDialogTitle,
} from "@lanjut/ui/components/alert-dialog";
import { Spinner } from "@lanjut/ui/components/spinner";
import { WarningIcon } from "@phosphor-icons/react";
import { type RefObject, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useLetterName } from "@/hooks/use-letter-name";
import {
  useEditorCodeStore,
  useLetterStore,
  useResumeStore,
  useSaveStatusStore,
} from "@/lib/store";
import {
  cancelLeave,
  dropAndLeave,
  type LeaveRequest,
  readOpenWork,
  saveAndLeave,
  useLeaveGuardStore,
} from "@/lib/store/leave-guard-store";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";
import { canSaveWork, type OpenWork, unsavedReason } from "@/lib/unsaved-work";

/** Where the open document stands, live while the dialog asks. */
function useOpenWork(item: LeaveRequest["item"]): OpenWork {
  useSaveStatusStore((state) => state.status);
  useLetterSaveStatusStore((state) => state.status);
  useEditorCodeStore((state) => state.draft);
  useResumeStore((state) => state.open);
  useLetterStore((state) => state.open);
  return readOpenWork(item);
}

/** After a close, the tab that takes over gets the focus, not the one that is gone. */
function returnsFocus(): boolean {
  return !useLeaveGuardStore.getState().closed;
}

/**
 * Asks before unsaved work leaves the screen: when its tab closes, or when the
 * person goes to another document or page and the save did not land.
 */
export function EditorLeaveDialog() {
  const request = useLeaveGuardStore((state) => state.request);
  // The last request keeps its words on screen while the dialog fades out.
  const [last, setLast] = useState<LeaveRequest | null>(request);
  if (request && request !== last) setLast(request);
  const cancel = useRef<HTMLButtonElement>(null);

  return (
    <AlertDialog
      open={request !== null}
      onOpenChange={(open) => {
        if (!open) cancelLeave();
      }}
    >
      <AlertDialogContent initialFocus={cancel} finalFocus={returnsFocus}>
        {last && <LeaveQuestion request={last} cancel={cancel} />}
      </AlertDialogContent>
    </AlertDialog>
  );
}

interface LeaveQuestionProps {
  request: LeaveRequest;
  cancel: RefObject<HTMLButtonElement | null>;
}

function LeaveQuestion(props: LeaveQuestionProps) {
  const { request, cancel } = props;
  const t = useTranslations("editor.leave");
  const nameOf = useLetterName();
  const title = request.letter ? nameOf(request.letter) : request.title;
  const saving = useLeaveGuardStore((state) => state.saving);
  const saveFailed = useLeaveGuardStore((state) => state.saveFailed);
  const work = useOpenWork(request.item);
  const reason = unsavedReason(work);
  const saved = reason === null;

  return (
    <>
      <AlertDialogHeader>
        <AlertDialogTitle>
          {t(`${request.kind}.title`, { title })}
        </AlertDialogTitle>
        <AlertDialogDescription>
          {t(`reason.${reason ?? "saved"}`, { item: request.item })}{" "}
          {!saved && t("dropNote")}
        </AlertDialogDescription>
      </AlertDialogHeader>

      {saveFailed && !saved && (
        <AlertDialogPanel>
          <Alert variant="destructive">
            <WarningIcon />
            <AlertDescription>
              {t("saveFailed", { item: request.item })}
            </AlertDescription>
          </Alert>
        </AlertDialogPanel>
      )}

      <AlertDialogFooter className="sm:flex-wrap">
        <AlertDialogCancel ref={cancel}>
          {t(`${request.kind}.stay`)}
        </AlertDialogCancel>
        {!saved && (
          <AlertDialogAction
            variant="destructive"
            disabled={saving}
            onClick={() => void dropAndLeave()}
          >
            {t(`${request.kind}.drop`)}
          </AlertDialogAction>
        )}
        {(saved || canSaveWork(work)) && (
          <AlertDialogAction
            disabled={saving}
            focusableWhenDisabled
            onClick={() => void saveAndLeave()}
          >
            {saving && <Spinner data-icon="inline-start" />}
            {t(`${request.kind}.${saved ? "leave" : "save"}`)}
          </AlertDialogAction>
        )}
      </AlertDialogFooter>
    </>
  );
}
