import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@lanjut/ui/components/alert";
import { Button } from "@lanjut/ui/components/button";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { A } from "@mobily/ts-belt";
import { PlusIcon, WarningIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { RESUME_GRID } from "@/components/platform/platform-resume-grid/platform-resume-grid";
import { useLetterActions } from "@/hooks/use-letter-actions";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { useLetterStore } from "@/lib/store";
import { LetterEmptyState } from "./letter-empty-state";
import { LetterGridItem } from "./letter-grid-item";
import { LetterUnreadableNotice } from "./letter-unreadable-notice";

/** The cover letters of one résumé, or the way to the first one. */
export function LetterList(props: { resumeId: string }) {
  const { resumeId } = props;
  const letters = useResumeLetters(resumeId);
  const status = useLetterStore((state) => state.indexStatus);

  return (
    <LetterListFrame>
      <LetterUnreadableNotice />
      {status === "error" && <LetterListError />}
      {status === "ready" && A.isEmpty(letters) && (
        <LetterEmptyState resumeId={resumeId} />
      )}
      {status === "ready" && !A.isEmpty(letters) && (
        <LetterCollection resumeId={resumeId} letters={letters} />
      )}
    </LetterListFrame>
  );
}

function LetterListFrame(props: { children: ReactNode }) {
  return (
    <ScrollArea className="h-full bg-muted">
      <div className="mx-auto flex min-h-full max-w-6xl flex-col gap-6 px-6 py-8">
        {props.children}
      </div>
    </ScrollArea>
  );
}

function LetterCollection(props: {
  resumeId: string;
  letters: ReadonlyArray<LetterIndexEntry>;
}) {
  const t = useTranslations("letter");
  const { write } = useLetterActions();

  return (
    <>
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold">{t("list.title")}</h2>
        <Button size="sm" onClick={() => void write(props.resumeId)}>
          <PlusIcon data-icon="inline-start" />
          {t("new.action")}
        </Button>
      </div>
      <div className="@container">
        <div className={RESUME_GRID}>
          {props.letters.map((letter) => (
            <LetterGridItem key={letter.id} letter={letter} />
          ))}
        </div>
      </div>
    </>
  );
}

function LetterListError() {
  const t = useTranslations("letter.list");

  return (
    <Alert>
      <WarningIcon />
      <AlertTitle>{t("errorTitle")}</AlertTitle>
      <AlertDescription>{t("errorDescription")}</AlertDescription>
    </Alert>
  );
}
