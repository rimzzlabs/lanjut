import { ScrollArea, ScrollBar } from "@lanjut/ui/components/scroll-area";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { cn } from "@lanjut/ui/lib/utils";
import { useTranslations } from "use-intl";
import { ResumeTab, TAB_BOX } from "./resume-tab";
import { useCloseResumeTab } from "./use-close-resume-tab";
import { useResumeTabs } from "./use-resume-tabs";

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
      className="flex min-w-0"
    >
      <ScrollArea className="min-w-0">
        <ul className="flex w-full gap-1">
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
        <ScrollBar orientation="horizontal" className="data-horizontal:h-1.5" />
      </ScrollArea>
    </nav>
  );
}

function ResumeTabSkeleton() {
  return (
    <li className={cn("flex items-center rounded-md bg-accent px-3", TAB_BOX)}>
      <Skeleton className="h-3.5 w-24 bg-foreground/10" />
    </li>
  );
}
