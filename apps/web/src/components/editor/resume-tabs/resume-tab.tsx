import { Button } from "@lanjut/ui/components/button";
import { ContextMenuTrigger } from "@lanjut/ui/components/context-menu";
import { cn } from "@lanjut/ui/lib/utils";
import { O } from "@mobily/ts-belt";
import { XIcon } from "@phosphor-icons/react";
import { type MouseEvent, useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { lostFocus, tabFocusTarget } from "@/lib/resume-tab-actions";
import { whenResumeShows } from "@/lib/store/resume-tab-changes";
import { ResumeTabLink } from "./resume-tab-link";
import { ResumeTabMenu } from "./resume-tab-menu";
import { ResumeTabRename } from "./resume-tab-rename";
import { useResumeTitle } from "./use-resume-tabs";

/** The box of a tab: as wide as its title, up to a limit. Then the row scrolls. */
export const TAB_BOX =
  "relative flex h-9 max-w-56 shrink-0 items-center max-sm:max-w-40";

const INACTIVE =
  "text-muted-foreground hover:text-foreground before:absolute before:inset-x-0 before:inset-y-0.5 before:rounded-sm before:transition-colors hover:before:bg-foreground/6 data-popup-open:before:bg-foreground/6";

// A finger has no hover, so an inactive tab shows its close button only to a
// mouse or to the keyboard. The space for it is in the link's padding.
const INACTIVE_CLOSE =
  "opacity-0 group-hover/tab:opacity-100 group-has-focus-visible/tab:opacity-100 pointer-coarse:hidden";

// The ghost button's own hover is the color of the active tab, so it would not
// show. The corner is concentric with the hover box of the tab, 4px outside it.
const CLOSE =
  "absolute right-1.5 rounded-[calc(var(--radius-sm)-4px)] hover:bg-foreground/10 dark:hover:bg-foreground/10";

const MIDDLE_BUTTON = 1;

interface ResumeTabProps {
  id: string;
  active: boolean;
  onClose: (id: string) => void;
  onDuplicate: (id: string, title: string) => void;
  onDelete: (id: string, title: string) => void;
}

export function ResumeTab(props: ResumeTabProps) {
  const { id, active, onClose } = props;
  const t = useTranslations("editor.resumeTabs");
  const title = useResumeTitle(id);
  const reduceMotion = useReducedMotionPreference();
  const item = useRef<HTMLLIElement>(null);
  const menuOpen = useRef(false);
  const [renaming, setRenaming] = useState(false);

  // The active tab can sit outside the part of the row that shows. The scroll
  // position belongs to the browser.
  useEffect(() => {
    if (!active) return;
    item.current?.scrollIntoView({
      block: "nearest",
      inline: "nearest",
      behavior: reduceMotion ? "instant" : "smooth",
    });
  }, [active, reduceMotion]);

  // A middle click closes the tab. The browser keeps its own use of that
  // button, the scroll cursor and a link in a new tab, out of the way.
  function onMouseDown(event: MouseEvent) {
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
      onOpenChange={(open) => {
        menuOpen.current = open;
      }}
      onRename={() => setRenaming(true)}
      onDuplicate={() => props.onDuplicate(id, title)}
      onClose={() => onClose(id)}
      onDelete={() => props.onDelete(id, title)}
    >
      <ContextMenuTrigger
        render={<li ref={item} />}
        onMouseDown={onMouseDown}
        onAuxClick={onAuxClick}
        className={cn(
          // The margin brings the curves into view with the active tab.
          "group/tab scroll-mx-2.5 transition-[color]",
          TAB_BOX,
          active && "resume-tab-joined z-10 text-foreground",
          !active && INACTIVE,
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
