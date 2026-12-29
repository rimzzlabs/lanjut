import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { O } from "@mobily/ts-belt";
import { PlusIcon } from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { PlatformResumeCreateSheet } from "@/components/platform/platform-resume-create/platform-resume-create-sheet";
import { useProfileResumes } from "@/hooks/use-profile-resumes";
import { hasUnopened } from "@/lib/resume-open-list";
import { tabFocusTarget } from "@/lib/resume-tab-actions";
import { whenResumeShows } from "@/lib/store/resume-tab-changes";
import { ResumeTabOpenList } from "./resume-tab-open-list";
import { useResumeTabs } from "./use-resume-tabs";

// The row ends 9px after its last tab, and the button follows it. A row that goes
// on ends its fade 9px before the button (`.resume-tab-row`), so the gap is the
// same in each state. For a finger the hit area reaches into that gap, never
// over a tab.
const PLACE =
  "relative z-10 mb-1 size-7 shrink-0 rounded-[min(var(--radius-md),8px)] border-0 pointer-coarse:after:absolute pointer-coarse:after:-inset-x-2 pointer-coarse:after:-top-2 pointer-coarse:after:-bottom-1";
// Each state is one step stronger. The ghost button's own hover is the color of
// the active tab in one theme and of the strip in the other.
const FILL =
  "bg-foreground/6 text-muted-foreground hover:bg-foreground/12 hover:text-foreground focus-visible:bg-foreground/12 focus-visible:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-expanded:bg-foreground/18 aria-expanded:text-foreground dark:hover:bg-foreground/12 dark:aria-expanded:bg-foreground/18";

// The trigger always announces a popup. When its click opens the sheet, there
// is none to announce.
const NO_POPUP = {
  "aria-haspopup": undefined,
  "aria-expanded": undefined,
  "aria-controls": undefined,
};

/** Gives the focus to the tab of a résumé, unless unsaved work stops the move. */
async function focusTabOnceOpen(id: string) {
  if (!(await whenResumeShows(id))) return;
  requestAnimationFrame(() => tabFocusTarget(O.Some(id))?.focus());
}

/**
 * Opens a saved résumé in a new tab, or makes a new one. With no saved résumé
 * left to open, a click goes straight to the create sheet. What follows a choice
 * waits until the popover is gone, so the focus that it gives back to the "+"
 * never takes it from the tab or from the sheet.
 */
export function ResumeTabAdd() {
  const [open, setOpen] = useState(false);
  const [creating, setCreating] = useState(false);
  const chosen = useRef<(() => void) | null>(null);
  const popup = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const t = useTranslations("editor.resumeTabs");
  const resumes = useProfileResumes();
  const { ready, ids } = useResumeTabs();
  // An open popover stays one, also when its last résumé goes away.
  const direct = !open && ready && !hasUnopened(resumes, ids);
  const name = direct ? t("new") : t("add");

  function onOpenChange(next: boolean) {
    if (!next || !direct) {
      setOpen(next);
      return;
    }
    // Safari gives a clicked button no focus, and the sheet returns it here.
    trigger.current?.focus();
    setCreating(true);
  }

  function choose(action: () => void) {
    chosen.current = action;
    setOpen(false);
  }

  function runChosen(isOpen: boolean) {
    if (isOpen) return;
    const action = chosen.current;
    chosen.current = null;
    action?.();
  }

  // On a touch screen, a focus on the search field brings up the keyboard.
  function initialFocus(openType: string) {
    const find = (name: string) =>
      popup.current?.querySelector<HTMLElement>(`[data-open-list-${name}]`);
    const search = openType === "touch" ? null : find("search");
    return search ?? find("create") ?? true;
  }

  return (
    <>
      <Popover
        open={open}
        onOpenChange={onOpenChange}
        onOpenChangeComplete={runChosen}
      >
        <Tooltip>
          <TooltipTrigger
            render={
              <PopoverTrigger
                ref={trigger}
                {...(direct && NO_POPUP)}
                render={
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    className={cn(PLACE, FILL)}
                  />
                }
              />
            }
          >
            <PlusIcon />
            <span className="sr-only">{name}</span>
          </TooltipTrigger>
          <TooltipContent>{name}</TooltipContent>
        </Tooltip>

        <PopoverContent
          ref={popup}
          align="start"
          initialFocus={initialFocus}
          className="w-56 max-w-[calc(100vw-1rem)] gap-0 p-1"
        >
          <PopoverTitle className="sr-only">{t("add")}</PopoverTitle>
          <ResumeTabOpenList
            onCreate={() => choose(() => setCreating(true))}
            onPick={(id) => choose(() => void focusTabOnceOpen(id))}
          />
        </PopoverContent>
      </Popover>

      <PlatformResumeCreateSheet open={creating} onOpenChange={setCreating} />
    </>
  );
}
