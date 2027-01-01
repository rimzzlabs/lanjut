import { Button } from "@lanjut/ui/components/button";
import { Kbd, KbdGroup } from "@lanjut/ui/components/kbd";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { ArrowUUpLeftIcon, ArrowUUpRightIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useOpenState } from "@/hooks/use-open-document";
import { shortcutKeys } from "@/lib/shortcut-keys";

export function EditorUndoRedo() {
  const canUndo = useOpenState((state) => state.canUndo);
  const canRedo = useOpenState((state) => state.canRedo);
  const undo = useOpenState((state) => state.undo);
  const redo = useOpenState((state) => state.redo);
  const t = useTranslations("editor.chrome");

  return (
    <div className="flex items-center">
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              size="icon-sm"
              variant="ghost"
              disabled={!canUndo}
              onClick={() => undo()}
            />
          }
        >
          <ArrowUUpLeftIcon />
          <span className="sr-only">{t("undo")}</span>
        </TooltipTrigger>
        <TooltipContent className="flex items-center gap-2">
          {t("undo")}
          <ShortcutHint keys={shortcutKeys("Z")} />
        </TooltipContent>
      </Tooltip>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              size="icon-sm"
              variant="ghost"
              disabled={!canRedo}
              onClick={() => redo()}
            />
          }
        >
          <ArrowUUpRightIcon />
          <span className="sr-only">{t("redo")}</span>
        </TooltipTrigger>
        <TooltipContent className="flex items-center gap-2">
          {t("redo")}
          <ShortcutHint keys={shortcutKeys("Z", { shift: true })} />
        </TooltipContent>
      </Tooltip>
    </div>
  );
}

function ShortcutHint(props: { keys: ReadonlyArray<string> }) {
  return (
    <KbdGroup>
      {props.keys.map((key) => (
        <Kbd key={key}>{key}</Kbd>
      ))}
    </KbdGroup>
  );
}
