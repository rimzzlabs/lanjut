import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuGroup,
  ContextMenuItem,
  ContextMenuSeparator,
} from "@lanjut/ui/components/context-menu";
import {
  ArrowLeftIcon,
  ArrowRightIcon,
  CopyIcon,
  PencilSimpleIcon,
  TrashIcon,
  XIcon,
} from "@phosphor-icons/react";
import { type ReactNode, useRef } from "react";
import { useTranslations } from "use-intl";
import type { TabStep } from "@/lib/resume-tabs";

export interface ResumeTabMenuActions {
  onRename: () => void;
  onDuplicate: () => void;
  onMove: (step: TabStep) => void;
  onClose: () => void;
  onDelete: () => void;
}

interface ResumeTabMenuProps extends ResumeTabMenuActions {
  /** The tab is the first or the last one of the row. */
  ends: { first: boolean; last: boolean };
  /** The name field has the browser's own menu. */
  disabled: boolean;
  onOpenChange: (open: boolean) => void;
  /** The tab, inside a `ContextMenuTrigger`. */
  children: ReactNode;
}

/**
 * The actions of one tab: on a right click, a long press, or the menu key. An
 * action runs once the menu is gone, so the focus that the menu gives back
 * never takes it from the name field, the next tab, or the dialog.
 */
export function ResumeTabMenu(props: ResumeTabMenuProps) {
  const t = useTranslations("platform.grid");
  const tt = useTranslations("editor.resumeTabs");
  const tu = useTranslations("ui");
  const chosen = useRef<(() => void) | null>(null);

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

  return (
    <ContextMenu
      disabled={props.disabled}
      onOpenChange={(open) => props.onOpenChange(open)}
      onOpenChangeComplete={runChosen}
    >
      {props.children}
      <ContextMenuContent className="min-w-44">
        <ContextMenuGroup>
          <ContextMenuItem onClick={choose(props.onRename)}>
            <PencilSimpleIcon /> {t("rename")}
          </ContextMenuItem>
          <ContextMenuItem onClick={choose(props.onDuplicate)}>
            <CopyIcon /> {t("duplicate")}
          </ContextMenuItem>
        </ContextMenuGroup>
        <ContextMenuSeparator />
        <ContextMenuGroup>
          <ContextMenuItem
            disabled={props.ends.first}
            onClick={choose(() => props.onMove(-1))}
          >
            <ArrowLeftIcon /> {tt("moveLeft")}
          </ContextMenuItem>
          <ContextMenuItem
            disabled={props.ends.last}
            onClick={choose(() => props.onMove(1))}
          >
            <ArrowRightIcon /> {tt("moveRight")}
          </ContextMenuItem>
        </ContextMenuGroup>
        <ContextMenuSeparator />
        <ContextMenuGroup>
          <ContextMenuItem onClick={choose(props.onClose)}>
            <XIcon /> {tu("close")}
          </ContextMenuItem>
        </ContextMenuGroup>
        <ContextMenuSeparator />
        <ContextMenuGroup>
          <ContextMenuItem
            variant="destructive"
            onClick={choose(props.onDelete)}
          >
            <TrashIcon /> {t("delete")}
          </ContextMenuItem>
        </ContextMenuGroup>
      </ContextMenuContent>
    </ContextMenu>
  );
}
