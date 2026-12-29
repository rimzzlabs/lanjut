import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { Button } from "@lanjut/ui/components/button";
import { ContextMenuTrigger } from "@lanjut/ui/components/context-menu";
import { cn } from "@lanjut/ui/lib/utils";
import { O } from "@mobily/ts-belt";
import { XIcon } from "@phosphor-icons/react";
import { type MouseEvent, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { lostFocus, tabFocusTarget } from "@/lib/resume-tab-actions";
import type { TabStep } from "@/lib/resume-tabs";
import { whenResumeShows } from "@/lib/store/resume-tab-changes";
import { ResumeTabLink } from "./resume-tab-link";
import { ResumeTabMenu } from "./resume-tab-menu";
import { ResumeTabRename } from "./resume-tab-rename";
import { useResumeTitle } from "./use-resume-tabs";

/**
 * The box of a tab: as wide as its title, up to a limit. Then the row scrolls.
 * On a strip with less room than that, a tab leaves 5.75rem of it for the "+",
 * its curves, and the fades, so the active one always fits whole.
 */
export const TAB_BOX =
  "relative flex h-9 max-w-[min(14rem,calc(100cqw-5.75rem))] shrink-0 items-center max-sm:max-w-[min(10rem,calc(100cqw-5.75rem))]";

const INACTIVE =
  "text-muted-foreground hover:text-foreground before:absolute before:inset-x-0 before:inset-y-0.5 before:rounded-sm before:transition-colors hover:before:bg-foreground/6 data-popup-open:before:bg-foreground/6";

// A dragged tab lies on top until it lands (`useTabGlide`).
const MOTION =
  "transition-[color] duration-(--motion-2) ease-(--ease-snappy) [&:is([data-dragged],[data-landing])]:z-20";

// A tab beside the dragged one. A transition that changes its direction goes on
// from where the tab is.
const MAKES_ROOM = "motion-safe:transition-[color,transform]";

// Over the other tabs the fill must hide what is under it: the hover color, mixed
// with the strip.
const INACTIVE_LIFTED =
  "[&:is([data-dragged],[data-landing])]:text-foreground [&:is([data-dragged],[data-landing])]:before:bg-[color-mix(in_srgb,var(--foreground)_6%,var(--tab-strip))]";

// A finger has no hover, so an inactive tab shows its close button only to a
// mouse or to the keyboard. The space for it is in the link's padding.
const INACTIVE_CLOSE =
  "opacity-0 group-hover/tab:opacity-100 group-has-focus-visible/tab:opacity-100 pointer-coarse:hidden";

// The ghost button's own hover is the color of the active tab, so it would not
// show. The corner is concentric with the hover box of the tab, 4px outside it.
const CLOSE =
  "absolute right-1.5 rounded-[calc(var(--radius-sm)-4px)] hover:bg-foreground/10 dark:hover:bg-foreground/10";

const MAIN_BUTTON = 0;
const MIDDLE_BUTTON = 1;

interface ResumeTabProps {
  id: string;
  active: boolean;
  ends: { first: boolean; last: boolean };
  onClose: (id: string) => void;
  onDuplicate: (id: string, title: string) => void;
  onDelete: (id: string, title: string) => void;
  onMove: (id: string, step: TabStep) => void;
}

export function ResumeTab(props: ResumeTabProps) {
  const { id, active, onClose } = props;
  const t = useTranslations("editor.resumeTabs");
  const title = useResumeTitle(id);
  const menuOpen = useRef(false);
  const [renaming, setRenaming] = useState(false);

  // Its `attributes` stay out: they make a button of the link's list item.
  const sortable = useSortable({
    id,
    disabled: { draggable: renaming },
    // The classes and `useTabGlide` move the tab.
    transition: null,
    animateLayoutChanges: () => false,
  });

  // Only the main button drags. On a Mac, Control makes a right click of it.
  function startDrag(event: MouseEvent<HTMLElement>) {
    if (event.button !== MAIN_BUTTON || event.ctrlKey) return;
    if ((event.target as Element).closest("button")) return;
    sortable.listeners?.onMouseDown?.(event);
  }

  // A middle click closes the tab. The browser keeps its own use of that
  // button, the scroll cursor and a link in a new tab, out of the way.
  function onMouseDown(event: MouseEvent<HTMLElement>) {
    startDrag(event);
    if (event.button === MIDDLE_BUTTON && !renaming) event.preventDefault();
  }

  function onAuxClick(event: MouseEvent) {
    if (event.button !== MIDDLE_BUTTON || renaming) return;
    event.preventDefault();
    onClose(id);
  }

  // The first click of a double click opens the résumé. The name waits for
  // it, and stays as it is when unsaved work stops the move.
  async function renameOnceOpen() {
    if (active || (await whenResumeShows(id))) setRenaming(true);
  }

  function endRename(byKeyboard: boolean) {
    setRenaming(false);
    if (!byKeyboard) return;
    requestAnimationFrame(() => {
      if (lostFocus(id)) tabFocusTarget(O.Some(id))?.focus();
    });
  }

  return (
    <ResumeTabMenu
      disabled={renaming}
      ends={props.ends}
      onOpenChange={(open) => {
        menuOpen.current = open;
      }}
      onRename={() => setRenaming(true)}
      onDuplicate={() => props.onDuplicate(id, title)}
      onMove={(step) => props.onMove(id, step)}
      onClose={() => onClose(id)}
      onDelete={() => props.onDelete(id, title)}
    >
      <ContextMenuTrigger
        render={<li />}
        ref={sortable.setNodeRef}
        style={{ transform: CSS.Translate.toString(sortable.transform) }}
        data-tab={id}
        data-dragged={sortable.isDragging ? "" : undefined}
        data-active-tab={active ? "" : undefined}
        onMouseDown={onMouseDown}
        onAuxClick={onAuxClick}
        className={cn(
          "group/tab",
          MOTION,
          TAB_BOX,
          sortable.isSorting && !sortable.isDragging && MAKES_ROOM,
          active && "resume-tab-joined z-10 text-foreground",
          !active && INACTIVE,
          !active && INACTIVE_LIFTED,
        )}
      >
        {renaming && (
          <ResumeTabRename id={id} title={title} onEnd={endRename} />
        )}
        {!renaming && (
          <>
            <ResumeTabLink
              id={id}
              title={title}
              active={active}
              isMenuOpen={() => menuOpen.current}
              onRename={() => setRenaming(true)}
              onMove={(step) => props.onMove(id, step)}
              onDoubleClick={() => void renameOnceOpen()}
            />
            <Button
              size="icon-xs"
              variant="ghost"
              className={cn(CLOSE, !active && INACTIVE_CLOSE)}
              onClick={() => onClose(id)}
            >
              <XIcon />
              <span className="sr-only">{t("close", { title })}</span>
            </Button>
          </>
        )}
      </ContextMenuTrigger>
    </ResumeTabMenu>
  );
}
