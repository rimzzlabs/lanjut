import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { Button } from "@lanjut/ui/components/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@lanjut/ui/components/dropdown-menu";
import { A } from "@mobily/ts-belt";
import {
  CopyIcon,
  PencilSimpleIcon,
  PlusIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useLetterActions } from "@/hooks/use-letter-actions";
import { useLetterName } from "@/hooks/use-letter-name";
import { useRouter } from "@/i18n/navigation";
import { type DocumentRef, editorHref, letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";
import {
  DOCUMENT_BUTTON,
  DOCUMENT_ICONS,
  DocumentControl,
  DocumentLabel,
  type DocumentName,
} from "./document-control";
import { DocumentMenuLetter } from "./document-menu-letter";

const { resume: ResumeIcon } = DOCUMENT_ICONS;

/** The value of the résumé in the menu. No letter has it: their ids are UUIDs. */
const RESUME = "resume";

interface DocumentMenuListProps {
  address: DocumentRef;
  letters: ReadonlyArray<LetterIndexEntry>;
  /** The letter on screen, if it is one of them. */
  current: LetterIndexEntry | undefined;
  frozen: boolean;
  onRename: (letter: LetterIndexEntry) => void;
  onDelete: (letter: LetterIndexEntry) => void;
}

/**
 * The menu of the documents of one résumé. A document opens at once. The other
 * actions run once the menu is gone, so the focus that it gives back never
 * takes it from a field or a dialog.
 */
export function DocumentMenuList(props: DocumentMenuListProps) {
  const { address, letters, current } = props;
  const t = useTranslations("letter");
  const tg = useTranslations("platform.grid");
  const nameOf = useLetterName();
  const router = useRouter();
  const { write, duplicate } = useLetterActions();
  const [open, setOpen] = useState(false);
  const chosen = useRef<(() => void) | null>(null);
  const resume: DocumentName = { kind: "resume", name: t("menu.resume") };
  const names = A.map(letters, toName);
  const letter = current ? toName(current) : toName(undefined);
  const shown = address.letterId === undefined ? resume : letter;

  function toName(item: LetterIndexEntry | undefined): DocumentName {
    return { kind: "letter", name: item ? nameOf(item) : t("title") };
  }

  function choose(action: () => void) {
    return () => {
      chosen.current = action;
    };
  }

  /** For a button that is no item of the menu, so its press closes nothing. */
  function closeWith(action: () => void) {
    chosen.current = action;
    setOpen(false);
  }

  function runChosen(isOpen: boolean) {
    if (isOpen) return;
    const action = chosen.current;
    chosen.current = null;
    action?.();
  }

  function onOpenDocument(value: string) {
    if (value === RESUME) void router.push(editorHref(address.id));
    else void router.push(letterHref({ id: value, resumeId: address.id }));
  }

  return (
    <DropdownMenu
      open={open}
      onOpenChange={setOpen}
      onOpenChangeComplete={runChosen}
    >
      <DocumentControl names={A.concat([resume, shown], names)}>
        <DropdownMenuTrigger
          render={
            <Button variant="ghost" size="sm" className={DOCUMENT_BUTTON} />
          }
        >
          <span className="sr-only">{t("menu.label")}: </span>
          <DocumentLabel {...shown} caret />
        </DropdownMenuTrigger>
      </DocumentControl>
      <DropdownMenuContent
        align="end"
        className="w-max max-w-[min(20rem,calc(100vw-1rem))] min-w-64 pointer-coarse:**:[[data-slot$=-item]]:min-h-11"
      >
        <DropdownMenuRadioGroup
          aria-label={t("menu.label")}
          value={address.letterId ?? RESUME}
          onValueChange={(value) => onOpenDocument(value as string)}
        >
          <DropdownMenuRadioItem closeOnClick value={RESUME}>
            <ResumeIcon /> {resume.name}
          </DropdownMenuRadioItem>
          {A.isNotEmpty(letters) && (
            <DropdownMenuGroup>
              <DropdownMenuLabel inset>{t("menu.letters")}</DropdownMenuLabel>
              {letters.map((item) => (
                <DocumentMenuLetter
                  key={item.id}
                  letter={item}
                  current={item.id === current?.id}
                  frozen={props.frozen}
                  onRename={() => closeWith(() => props.onRename(item))}
                  onDelete={() => closeWith(() => props.onDelete(item))}
                />
              ))}
            </DropdownMenuGroup>
          )}
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuGroup>
          <DropdownMenuItem
            disabled={props.frozen}
            onClick={choose(() => void write(address.id))}
          >
            <PlusIcon /> {t("menu.new")}
          </DropdownMenuItem>
          {current && (
            <>
              <DropdownMenuItem
                disabled={props.frozen}
                onClick={choose(() => void duplicate(current))}
              >
                <CopyIcon /> {t("duplicate.action")}
              </DropdownMenuItem>
              <DropdownMenuItem
                disabled={props.frozen}
                onClick={choose(() => props.onRename(current))}
              >
                <PencilSimpleIcon /> {tg("rename")}
              </DropdownMenuItem>
              <DropdownMenuItem
                variant="destructive"
                disabled={props.frozen}
                onClick={choose(() => props.onDelete(current))}
              >
                <TrashIcon /> {tg("delete")}
              </DropdownMenuItem>
            </>
          )}
        </DropdownMenuGroup>
        <DocumentMenuNote />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/** Says when some letters are on the device and do not show in the menu. */
function DocumentMenuNote() {
  const t = useTranslations("letter.menu");
  const failed = useLetterStore((state) => state.indexStatus === "error");
  const count = useLetterStore((state) => state.unreadableCount);

  if (!failed && count === 0) return null;
  return (
    <>
      <DropdownMenuSeparator />
      <DropdownMenuGroup>
        <DropdownMenuLabel className="font-normal text-pretty">
          {failed ? t("failed") : t("unreadable", { count })}
        </DropdownMenuLabel>
      </DropdownMenuGroup>
    </>
  );
}
