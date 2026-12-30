import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { Button } from "@lanjut/ui/components/button";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { CaretLeftIcon, EnvelopeSimpleIcon } from "@phosphor-icons/react";
import { type ReactNode, useState } from "react";
import { useTranslations } from "use-intl";
import { SaveStateIcon } from "@/components/editor/resume-tabs/resume-tab-icon";
import { PlatformResumeActionRename } from "@/components/platform/platform-resume-action-rename";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useLetterName } from "@/hooks/use-letter-name";
import { useOpenLetter } from "@/hooks/use-open-letter";
import { useResumeLetters } from "@/hooks/use-resume-letters";
import { Link, useRouter } from "@/i18n/navigation";
import { lettersHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";
import { LetterItemMenu } from "../letter-item-menu";
import { LetterAddMenu } from "./letter-add-menu";

/** A letter that goes past this is still fine, and a note says so. */
const PAGES_BY_INTENT = 1;

/** The bar above the letter. The tab of the résumé joins it, so both are on `card`. */
function LetterBarFrame(props: { children: ReactNode }) {
  return (
    <div className="flex h-12 min-w-0 items-center gap-2 border-b bg-card px-2 md:px-4">
      {props.children}
    </div>
  );
}

/** The bar until the letter is read. */
export function LetterBarSkeleton() {
  return (
    <LetterBarFrame>
      <Skeleton className="ml-2 h-4 w-48" />
    </LetterBarFrame>
  );
}

/** The letter on screen: its name, its length, and the way to another one. */
export function LetterBar(props: { pages: number }) {
  const letter = useOpenLetter((open) => open);
  const loading = useDocumentStage() === "loading";

  if (loading || !letter) return <LetterBarSkeleton />;
  return (
    <LetterBarFrame>
      <AllLettersLink resumeId={letter.resumeId} />
      <LetterName key={letter.id} letter={letter} />
      <div className="ml-auto flex shrink-0 items-center gap-1">
        <LetterLength pages={props.pages} />
        <LetterMenu key={letter.id} letter={letter} />
        <LetterAddMenu letter={letter} />
      </div>
    </LetterBarFrame>
  );
}

/** Back to the list, once there is more than one letter to choose from. */
function AllLettersLink(props: { resumeId: string }) {
  const { resumeId } = props;
  const t = useTranslations("letter.editor");
  const { length } = useResumeLetters(resumeId);

  if (length < 2) return null;
  return (
    <Button
      size="sm"
      variant="ghost"
      nativeButton={false}
      className="shrink-0"
      render={<Link href={lettersHref(resumeId)} />}
    >
      <CaretLeftIcon data-icon="inline-start" />
      <span className="max-md:sr-only">{t("all", { count: length })}</span>
    </Button>
  );
}

/** The name, which opens its rename dialog. */
function LetterName(props: { letter: ResolvedLetter }) {
  const { letter } = props;
  const t = useTranslations("letter.editor");
  const nameOf = useLetterName();
  const renameLetter = useLetterStore((state) => state.renameLetter);
  const status = useLetterSaveStatusStore((state) => state.status);
  const justSaved = useLetterSaveStatusStore((state) => state.justSaved);
  const [open, setOpen] = useState(false);
  const { company } = letter.recipient;

  return (
    <>
      <Button
        size="sm"
        variant="ghost"
        className="min-w-0 shrink justify-start"
        onClick={() => setOpen(true)}
      >
        <SaveStateIcon status={status} justSaved={justSaved}>
          <EnvelopeSimpleIcon aria-hidden className="size-4 shrink-0" />
        </SaveStateIcon>
        <span className="truncate">
          {nameOf({ title: letter.title, company })}
        </span>
        <span className="sr-only">, {t("rename")}</span>
      </Button>
      <PlatformResumeActionRename
        key={letter.title}
        item="letter"
        resume={letter}
        onRename={renameLetter}
        open={open}
        onOpenChange={setOpen}
      />
    </>
  );
}

function LetterMenu(props: { letter: ResolvedLetter }) {
  const { id, resumeId, title, recipient } = props.letter;
  const router = useRouter();

  return (
    <LetterItemMenu
      letter={{ id, title, company: recipient.company }}
      onDeleted={() => void router.replace(lettersHref(resumeId))}
    />
  );
}

/** Says quietly that the letter goes past its one page. */
function LetterLength(props: { pages: number }) {
  const { pages } = props;
  const t = useTranslations("letter.editor");
  const isLong = pages > PAGES_BY_INTENT;

  // The region stays, so a screen reader hears the note when it comes.
  return (
    <output className="px-1 text-xs text-muted-foreground">
      {isLong && (
        <>
          <span className="max-lg:hidden">{t("pages", { count: pages })}</span>
          <span className="lg:hidden">{t("pagesShort", { count: pages })}</span>
        </>
      )}
    </output>
  );
}
