import { Button } from "@lanjut/ui/components/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { TrashIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";

const TOOLTIP_DELAY = 100;

/** Asks to delete the active profile, at the end of its name row. */
export function ProfileMenuDeleteButton(props: { onDelete: () => void }) {
  const t = useTranslations("profile");

  return (
    <Tooltip>
      <TooltipTrigger
        delay={TOOLTIP_DELAY}
        render={
          <Button
            variant="ghost"
            size="icon"
            className="shrink-0 text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
            onClick={props.onDelete}
          />
        }
      >
        <TrashIcon />
        <span className="sr-only">{t("deleteTitle")}</span>
      </TooltipTrigger>
      <TooltipContent>{t("deleteTitle")}</TooltipContent>
    </Tooltip>
  );
}
