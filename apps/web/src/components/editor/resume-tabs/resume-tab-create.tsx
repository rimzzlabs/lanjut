import { Button } from "@lanjut/ui/components/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { PlusIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { PlatformResumeCreateSheet } from "@/components/platform/platform-resume-create/platform-resume-create-sheet";

// The button reaches into the empty end of the tab row, so the plus stands about
// 11px from the last tab and keeps its 32px hit area. The box that shows on
// hover and focus is smaller, so it clears the tab and its curve. A row that
// goes on under the button ends in a fade before it (`.resume-tab-row`), so the
// distance is the same in each state.
const PLACE = "relative z-10 mb-0.5 -ml-2.25 shrink-0";
const BOX =
  "text-muted-foreground before:absolute before:inset-1 before:rounded-[calc(var(--radius-sm)-4px)] before:transition-colors hover:bg-transparent hover:before:bg-foreground/6 focus-visible:border-transparent focus-visible:ring-0 focus-visible:before:ring-2 focus-visible:before:ring-ring dark:hover:bg-transparent [&_svg]:relative";

/** Makes a new résumé, which opens in a new tab. */
export function ResumeTabCreate() {
  const [open, setOpen] = useState(false);
  const t = useTranslations("editor.resumeTabs");

  return (
    <>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              size="icon-sm"
              variant="ghost"
              className={cn(PLACE, BOX)}
              onClick={() => setOpen(true)}
            />
          }
        >
          <PlusIcon />
          <span className="sr-only">{t("create")}</span>
        </TooltipTrigger>
        <TooltipContent>{t("create")}</TooltipContent>
      </Tooltip>

      <PlatformResumeCreateSheet open={open} onOpenChange={setOpen} />
    </>
  );
}
