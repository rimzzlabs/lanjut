import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { cn } from "@lanjut/ui/lib/utils";
import type { WheelEvent } from "react";
import { useTranslations } from "use-intl";
import { ResumeTab, TAB_BOX } from "./resume-tab";
import { useCloseResumeTab } from "./use-close-resume-tab";
import { useResumeTabs } from "./use-resume-tabs";

/** The row has no scroll bar, so a plain mouse wheel moves it sideways. */
function scrollSideways(event: WheelEvent<HTMLElement>) {
  if (Math.abs(event.deltaX) > Math.abs(event.deltaY)) return;
  event.currentTarget
    .querySelector('[data-slot="scroll-area-viewport"]')
    ?.scrollBy({ left: event.deltaY });
}

/**
 * The open résumés as links, because each one has an address: a tab is a move
 * to another page, not a panel of this one.
 */
export function ResumeTabList() {
  const t = useTranslations("editor.resumeTabs");
  const { ready, ids, activeId } = useResumeTabs();
  const close = useCloseResumeTab();

  return (
    <nav
      id="tour-resume-tabs"
      aria-label={t("label")}
      aria-busy={!ready}
      onWheel={scrollSideways}
      className="flex min-w-0"
    >
      <ScrollArea className="min-w-0">
        {/* The padding keeps the curves of the first and the last tab inside
            the scroll box. */}
        <ul className="isolate flex w-max gap-1 px-2.5">
          {!ready && <ResumeTabSkeleton />}
          {ready &&
            ids.map((id) => (
              <ResumeTab
                key={id}
                id={id}
                active={id === activeId}
                onClose={close}
              />
            ))}
        </ul>
      </ScrollArea>
    </nav>
  );
}

function ResumeTabSkeleton() {
  return (
    <li className={cn("resume-tab-joined gap-2 pr-8 pl-3", TAB_BOX)}>
      <Skeleton className="size-4 bg-foreground/10" />
      <Skeleton className="h-3.5 w-24 bg-foreground/10" />
    </li>
  );
}
