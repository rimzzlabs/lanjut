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
import { tabFocusTarget } from "@/lib/resume-tab-actions";
import { whenResumeShows } from "@/lib/store/resume-tab-changes";
import { ResumeTabOpenList } from "./resume-tab-open-list";

// The button reaches into the empty end of the tab row, so the plus stands about
// 11px from the last tab and keeps its 32px hit area. The box that shows on
// hover and focus is smaller, so it clears the tab and its curve. A row that
// goes on under the button ends in a fade before it (`.resume-tab-row`), so the
// distance is the same in each state.
const PLACE = "relative z-10 mb-0.5 -ml-2.25 shrink-0";
const BOX =
  "text-muted-foreground before:absolute before:inset-1 before:rounded-[calc(var(--radius-sm)-4px)] before:transition-colors hover:bg-transparent hover:before:bg-foreground/6 data-popup-open:before:bg-foreground/6 focus-visible:border-transparent focus-visible:ring-0 focus-visible:before:ring-2 focus-visible:before:ring-ring dark:hover:bg-transparent [&_svg]:relative";

/** Gives the focus to the tab of a résumé, unless unsaved work stops the move. */
async function focusTabOnceOpen(id: string) {
  if (!(await whenResumeShows(id))) return;
  requestAnimationFrame(() => tabFocusTarget(O.Some(id))?.focus());
}

/**
 * Opens a saved résumé in a new tab, or makes a new one. What follows a choice
 * waits until the popover is gone, so the focus that it gives back to the "+"
 * never takes it from the tab or from the sheet.
 */
export function ResumeTabAdd() {
  const [open, setOpen] = useState(false);
  const [creating, setCreating] = useState(false);
  const chosen = useRef<(() => void) | null>(null);
  const popup = useRef<HTMLDivElement>(null);
  const t = useTranslations("editor.resumeTabs");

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
        onOpenChange={setOpen}
        onOpenChangeComplete={runChosen}
      >
        <Tooltip>
          <TooltipTrigger
            render={
              <PopoverTrigger
                render={
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    className={cn(PLACE, BOX)}
                  />
                }
              />
            }
          >
            <PlusIcon />
            <span className="sr-only">{t("add")}</span>
          </TooltipTrigger>
          <TooltipContent>{t("add")}</TooltipContent>
        </Tooltip>

        <PopoverContent
          ref={popup}
          align="start"
          initialFocus={initialFocus}
          className="max-w-[calc(100vw-1rem)] gap-0 p-1"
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
