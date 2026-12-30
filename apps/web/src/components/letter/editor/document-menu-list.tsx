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
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import {
  CaretDownIcon,
  CopyIcon,
  PencilSimpleIcon,
  PlusIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import { type ReactNode, useRef } from "react";
import { useTranslations } from "use-intl";
import {
  DOCUMENT_BUTTON,
  STRIP_SHADE,
} from "@/components/editor/resume-tabs/strip-button";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { useLetterActions } from "@/hooks/use-letter-actions";
import { useLetterName } from "@/hooks/use-letter-name";
import { useRouter } from "@/i18n/navigation";
import { type DocumentRef, editorHref, letterHref } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";

/** The value of the résumé in the menu. No letter has it: their ids are UUIDs. */
const RESUME = "resume";

interface DocumentMenuListProps {
  address: DocumentRef;
  letters: ReadonlyArray<LetterIndexEntry>;
  /** The letter on screen, if it is one of them. */
  current: LetterIndexEntry | undefined;
  frozen: boolean;
  onRename: () => void;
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
  const chosen = useRef<(() => void) | null>(null);
  const names = A.map(letters, nameOf);
  const letterName = current ? nameOf(current) : t("title");
  const shown = address.letterId === undefined ? t("menu.resume") : letterName;

  function choose(action: () => void) {
    return () => {
      chosen.current = action;
    };
  }

  function runChosen(open: boolean) {
    if (open) return;
    const action = chosen.current;
    chosen.current = null;
    action?.();
  }

  function onOpenDocument(value: string) {
    if (value === RESUME) void router.push(editorHref(address.id));
    else void router.push(letterHref({ id: value, resumeId: address.id }));
  }

  return (
    <DropdownMenu onOpenChangeComplete={runChosen}>
      <TriggerRoom names={A.concat([t("menu.resume"), shown], names)}>
        <DropdownMenuTrigger
          render={
            <Button
              variant="ghost"
              size="sm"
              className={cn(
                DOCUMENT_BUTTON,
                STRIP_SHADE,
                "col-start-1 row-start-1 max-w-full justify-self-end",
              )}
            />
          }
        >
          <span className="sr-only">{t("menu.label")}: </span>
          <span className="truncate">{shown}</span>
          <CaretDownIcon aria-hidden className="size-3" />
        </DropdownMenuTrigger>
      </TriggerRoom>
      <DropdownMenuContent
        align="end"
        className="w-64 max-w-[calc(100vw-1rem)] pointer-coarse:**:[[role^=menuitem]]:min-h-11"
      >
        <DropdownMenuRadioGroup
          aria-label={t("menu.label")}
          value={address.letterId ?? RESUME}
          onValueChange={(value) => onOpenDocument(value as string)}
        >
          <DropdownMenuRadioItem closeOnClick value={RESUME}>
            {t("menu.resume")}
          </DropdownMenuRadioItem>
          {letters.map((letter) => (
            <DropdownMenuRadioItem
              key={letter.id}
              closeOnClick
              value={letter.id}
            >
              <TruncatedLabel text={nameOf(letter)} className="min-w-0" />
            </DropdownMenuRadioItem>
          ))}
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
                onClick={choose(props.onRename)}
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

/**
 * Keeps the room of the longest name, so the tabs beside the menu have the same
 * width on each document. The button itself is as wide as its own name.
 */
function TriggerRoom(props: {
  names: ReadonlyArray<string>;
  children: ReactNode;
}) {
  return (
    <div className="ml-2 grid max-w-28 shrink-0 grid-cols-[minmax(0,auto)] items-end sm:max-w-48">
      {props.names.map((name, index) => (
        <span
          // biome-ignore lint/suspicious/noArrayIndexKey: two letters can share a name, and a row holds nothing but its width
          key={index}
          aria-hidden
          className="invisible col-start-1 row-start-1 h-0 truncate pr-6 pl-2 text-sm font-medium"
        >
          {name}
        </span>
      ))}
      {props.children}
    </div>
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
