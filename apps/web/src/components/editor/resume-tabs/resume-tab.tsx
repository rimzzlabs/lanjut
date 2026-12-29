import { Button } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { XIcon } from "@phosphor-icons/react";
import { type MouseEvent, useEffect, useRef } from "react";
import { useTranslations } from "use-intl";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { Link } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { useResumeTitle } from "./use-resume-tabs";

/** The box of a tab. Tabs shrink to the smallest width first, then the row scrolls. */
export const TAB_BOX = "h-9 w-48 min-w-28 max-sm:w-40";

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
        "relative flex items-center rounded-md text-muted-foreground transition-colors",
        TAB_BOX,
        active && "bg-accent text-foreground",
        !active && "hover:bg-accent/50 hover:text-foreground",
      )}
    >
      <Link
        href={editorHref(id)}
        data-resume-tab={id}
        aria-current={active ? "page" : undefined}
        draggable={false}
        className="flex h-full min-w-0 flex-1 items-center rounded-md pr-8 pl-3 text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
      >
        <TruncatedLabel text={title} className="min-w-0" />
      </Link>
      <Button
        size="icon-xs"
        variant="ghost"
        className="absolute right-1.5"
        onClick={() => onClose(id)}
      >
        <XIcon />
        <span className="sr-only">{t("close", { title })}</span>
      </Button>
    </li>
  );
}
