import type { LetterIndexEntry } from "@lanjut/resume/letter/letter";
import { Button } from "@lanjut/ui/components/button";
import { DropdownMenuRadioItem } from "@lanjut/ui/components/dropdown-menu";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import type { KeyboardEvent, ReactNode } from "react";
import { useTranslations } from "use-intl";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { useLetterName } from "@/hooks/use-letter-name";
import { DOCUMENT_ICONS } from "./document-control";

const { letter: LetterIcon } = DOCUMENT_ICONS;

/** The Mac key with the name "delete" sends Backspace. */
const DELETE_KEYS: ReadonlyArray<string> = ["Delete", "Backspace"];

// Out of sight, a button takes no press, so a tap on its place opens the letter.
const ON_ROW =
  "pointer-events-none opacity-0 group-hover/letter:pointer-events-auto group-hover/letter:opacity-100 peer-data-highlighted/letter:pointer-events-auto peer-data-highlighted/letter:opacity-100";

interface DocumentMenuLetterProps {
  letter: LetterIndexEntry;
  /** It is on screen, so its actions are the ones at the end of the menu. */
  current: boolean;
  frozen: boolean;
  onRename: () => void;
  onDelete: () => void;
}

/**
 * A letter in the document menu. A menu item can hold no buttons, so Rename and
 * Delete are menu items beside it, over its end. They stay out of the arrow
 * keys: on the row, F2 renames the letter and Delete deletes it.
 */
export function DocumentMenuLetter(props: DocumentMenuLetterProps) {
  const { letter, current, frozen } = props;
  const t = useTranslations("letter.menu");
  const tg = useTranslations("platform.grid");
  const name = useLetterName()(letter);

  function onKeyDown(event: KeyboardEvent) {
    const renames = event.key === "F2";
    if (!renames && !DELETE_KEYS.includes(event.key)) return;
    event.preventDefault();
    if (frozen) return;
    if (renames) props.onRename();
    else props.onDelete();
  }

  return (
    <div className="group/letter relative">
      <DropdownMenuRadioItem
        closeOnClick
        value={letter.id}
        aria-keyshortcuts={frozen ? undefined : "F2 Delete"}
        onKeyDown={onKeyDown}
        className={cn(
          "peer/letter group-has-[button:hover]/letter:bg-accent",
          !current && "pr-14 [@media(hover:none)]:pr-8",
        )}
      >
        <LetterIcon />
        <TruncatedLabel text={name} className="min-w-0" />
      </DropdownMenuRadioItem>
      {!current && (
        <>
          <LetterAction
            tip={tg("rename")}
            name={t("rename", { name })}
            disabled={frozen}
            onClick={props.onRename}
            className="right-7 hover:bg-foreground/10 hover:text-foreground dark:hover:bg-foreground/10"
          >
            <PencilSimpleIcon />
          </LetterAction>
          <LetterAction
            tip={tg("delete")}
            name={t("delete", { name })}
            disabled={frozen}
            onClick={props.onDelete}
            className="right-1 hover:bg-destructive/10 hover:text-destructive dark:hover:bg-destructive/20"
          >
            <TrashIcon />
          </LetterAction>
        </>
      )}
    </div>
  );
}

interface LetterActionProps {
  tip: string;
  /** The accessible name, with the name of the letter. */
  name: string;
  disabled: boolean;
  onClick: () => void;
  className: string;
  children: ReactNode;
}

function LetterAction(props: LetterActionProps) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-xs"
            role="menuitem"
            tabIndex={-1}
            aria-label={props.name}
            disabled={props.disabled}
            // It still takes the press, which else opens the letter under it.
            focusableWhenDisabled
            onClick={props.onClick}
          />
        }
        className={cn(
          "absolute inset-y-0 my-auto border-0 text-muted-foreground transition-colors aria-disabled:text-muted-foreground/50 aria-disabled:hover:bg-transparent aria-disabled:hover:text-muted-foreground/50 [&_svg]:size-4 [@media(hover:none)]:hidden",
          ON_ROW,
          props.className,
        )}
      >
        {props.children}
      </TooltipTrigger>
      <TooltipContent>{props.tip}</TooltipContent>
    </Tooltip>
  );
}
