import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { ArrowsClockwiseIcon, EnvelopeSimpleIcon } from "@phosphor-icons/react";
import { type ReactNode, useState } from "react";
import { useTranslations } from "use-intl";
import { SaveStateIcon } from "@/components/editor/resume-tabs/resume-tab-icon";
import { PlatformResumeActionRename } from "@/components/platform/platform-resume-action-rename";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useLetterStore } from "@/lib/store";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";
import { LetterMatchForm } from "./letter-match-form";

/** A letter that goes past this is still fine, and a note says so. */
const PAGES_BY_INTENT = 1;

/** The strip above the letter, where a résumé has its tabs. */
function LetterBarFrame(props: { children: ReactNode }) {
  return (
    <div className="flex h-10 min-w-0 items-center gap-2 bg-border px-2 dark:bg-background">
      {props.children}
    </div>
  );
}

/** The bar until the letter is read. */
export function LetterBarSkeleton() {
  return (
    <LetterBarFrame>
      <Skeleton className="ml-2 h-4 w-48 bg-foreground/10" />
    </LetterBarFrame>
  );
}

interface LetterBarProps {
  pages: number;
  /** Another window edits the letter, so its name and its look stay. */
  frozen: boolean;
}

/** The name of the letter and its save state, its length, and its match. */
export function LetterBar(props: LetterBarProps) {
  const { pages, frozen } = props;
  const letter = useLetterStore((state) => state.open);
  const stage = useDocumentStage();

  if (stage === "loading") return <LetterBarSkeleton />;
  if (stage === "missing" || !letter) {
    return <LetterBarFrame>{null}</LetterBarFrame>;
  }
  return (
    <LetterBarFrame>
      <LetterName letter={letter} disabled={frozen} />
      <div className="ml-auto flex shrink-0 items-center gap-2">
        <LetterLength pages={pages} />
        <LetterMatch disabled={frozen} />
      </div>
    </LetterBarFrame>
  );
}

/** The name, which opens its rename dialog. */
function LetterName(props: {
  letter: { id: string; title: string };
  disabled: boolean;
}) {
  const { letter, disabled } = props;
  const t = useTranslations("letter.editor");
  const renameLetter = useLetterStore((state) => state.renameLetter);
  const status = useLetterSaveStatusStore((state) => state.status);
  const justSaved = useLetterSaveStatusStore((state) => state.justSaved);
  const [open, setOpen] = useState(false);

  return (
    <>
      <Button
        size="sm"
        variant="ghost"
        disabled={disabled}
        className="min-w-0 shrink justify-start"
        onClick={() => setOpen(true)}
      >
        <SaveStateIcon status={status} justSaved={justSaved}>
          <EnvelopeSimpleIcon aria-hidden className="size-4 shrink-0" />
        </SaveStateIcon>
        <span className="truncate">{letter.title}</span>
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

/** Says quietly that the letter goes past its one page. */
function LetterLength(props: { pages: number }) {
  const { pages } = props;
  const t = useTranslations("letter.editor");
  const isLong = pages > PAGES_BY_INTENT;

  // The region stays, so a screen reader hears the note when it comes.
  return (
    <output className="text-xs text-muted-foreground">
      {isLong && (
        <>
          <span className="max-lg:hidden">{t("pages", { count: pages })}</span>
          <span className="lg:hidden">{t("pagesShort", { count: pages })}</span>
        </>
      )}
    </output>
  );
}

function LetterMatch(props: { disabled: boolean }) {
  const t = useTranslations("letter.editor");
  const [open, setOpen] = useState(false);

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        render={<Button size="sm" variant="ghost" disabled={props.disabled} />}
      >
        <ArrowsClockwiseIcon data-icon="inline-start" />
        <span className="max-sm:sr-only">{t("match")}</span>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-80">
        <PopoverHeader>
          <PopoverTitle>{t("match")}</PopoverTitle>
          <PopoverDescription>{t("matchHint")}</PopoverDescription>
        </PopoverHeader>
        <LetterMatchForm id="letter-bar-match" onDone={() => setOpen(false)} />
      </PopoverContent>
    </Popover>
  );
}
