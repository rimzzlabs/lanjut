import { Button } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { FileTextIcon, XIcon } from "@phosphor-icons/react";
import { type MouseEvent, useEffect, useRef } from "react";
import { useTranslations } from "use-intl";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { Link } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { useResumeTitle } from "./use-resume-tabs";

/** The box of a tab: as wide as its title, up to a limit. Then the row scrolls. */
export const TAB_BOX =
  "relative flex h-9 max-w-56 shrink-0 items-center max-sm:max-w-40";

const INACTIVE =
  "text-muted-foreground hover:text-foreground before:absolute before:inset-x-0 before:top-0 before:bottom-1 before:rounded-sm before:transition-colors hover:before:bg-foreground/6";

// A finger has no hover, so an inactive tab shows its close button only to a
// mouse or to the keyboard. The space for it is in the link's padding.
const INACTIVE_CLOSE =
  "opacity-0 group-hover/tab:opacity-100 group-has-focus-visible/tab:opacity-100 pointer-coarse:hidden";

const MIDDLE_BUTTON = 1;

interface ResumeTabProps {
  id: string;
  active: boolean;
  onClose: (id: string) => void;
}

export function ResumeTab(props: ResumeTabProps) {
  const { id, active, onClose } = props;
  const t = useTranslations("editor.resumeTabs");
  const title = useResumeTitle(id);
  const reduceMotion = useReducedMotionPreference();
  const item = useRef<HTMLLIElement>(null);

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
    if (event.button === MIDDLE_BUTTON) event.preventDefault();
  }

  function onAuxClick(event: MouseEvent) {
    if (event.button !== MIDDLE_BUTTON) return;
    event.preventDefault();
    onClose(id);
  }

  return (
    <li
      ref={item}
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
      <Link
        href={editorHref(id)}
        data-resume-tab={id}
        aria-current={active ? "page" : undefined}
        draggable={false}
        className="relative flex h-full min-w-0 flex-1 items-center gap-2 rounded-t-sm pr-8 pl-3 text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
      >
        <FileTextIcon
          aria-hidden
          className={cn("size-4 shrink-0", active && "text-primary-ink")}
        />
        <TruncatedLabel text={title} className="min-w-0" />
      </Link>
      <Button
        size="icon-xs"
        variant="ghost"
        className={cn("absolute right-1.5", !active && INACTIVE_CLOSE)}
        onClick={() => onClose(id)}
      >
        <XIcon />
        <span className="sr-only">{t("close", { title })}</span>
      </Button>
    </li>
  );
}
