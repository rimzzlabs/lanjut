import { cn } from "@lanjut/ui/lib/utils";
import { FileTextIcon } from "@phosphor-icons/react";
import type { KeyboardEvent, MouseEvent } from "react";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { Link } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { isApplePlatform } from "@/lib/shortcut-keys";

interface ResumeTabLinkProps {
  id: string;
  title: string;
  active: boolean;
  isMenuOpen: () => boolean;
  onRename: () => void;
  onDoubleClick: () => void;
}

/** Opens the menu of the tab under its left edge, as a right click there does. */
function openMenuAt(link: HTMLElement) {
  const box = link.getBoundingClientRect();
  link.dispatchEvent(
    new MouseEvent("contextmenu", {
      bubbles: true,
      cancelable: true,
      clientX: box.left,
      clientY: box.bottom,
    }),
  );
}

export function ResumeTabLink(props: ResumeTabLinkProps) {
  const { id, title, active } = props;

  // A click on the active tab, or the second one of a double click, must not
  // add the same page to the history again. The end of a long press that
  // opened the menu must not open the résumé.
  function onClick(event: MouseEvent) {
    const modified = event.metaKey || event.ctrlKey || event.shiftKey;
    const repeated = !modified && (active || event.detail > 1);
    if (repeated || props.isMenuOpen()) event.preventDefault();
  }

  // Elsewhere the browser turns the menu keys into a right click by itself.
  function onKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.key === "F2") {
      event.preventDefault();
      props.onRename();
      return;
    }
    const isMenuKey =
      event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey);
    if (!isMenuKey || !isApplePlatform()) return;
    event.preventDefault();
    openMenuAt(event.currentTarget);
  }

  return (
    <Link
      href={editorHref(id)}
      data-resume-tab={id}
      aria-current={active ? "page" : undefined}
      aria-keyshortcuts="F2"
      draggable={false}
      onClick={onClick}
      onDoubleClick={props.onDoubleClick}
      onKeyDown={onKeyDown}
      className="relative flex h-full min-w-0 flex-1 items-center gap-2 rounded-t-sm pr-8 pl-3 text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
    >
      <FileTextIcon
        aria-hidden
        className={cn("size-4 shrink-0", active && "text-primary-ink")}
      />
      <TruncatedLabel text={title} className="min-w-0" />
    </Link>
  );
}
