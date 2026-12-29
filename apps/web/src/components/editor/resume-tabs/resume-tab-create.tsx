import { Button } from "@lanjut/ui/components/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { PlusIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { PlatformResumeCreateSheet } from "@/components/platform/platform-resume-create/platform-resume-create-sheet";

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
              className="mb-0.5 shrink-0 text-muted-foreground"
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
