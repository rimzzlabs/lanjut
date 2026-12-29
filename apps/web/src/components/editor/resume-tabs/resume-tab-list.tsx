import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { cn } from "@lanjut/ui/lib/utils";
import { useState, type WheelEvent } from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { PlatformResumeActionDelete } from "@/components/platform/platform-resume-action-delete";
import { useRouter } from "@/i18n/navigation";
import { editorHref } from "@/lib/routes";
import { duplicateTab } from "@/lib/store/resume-tab-changes";
import { ResumeTab, TAB_BOX } from "./resume-tab";
import { useCloseResumeTab } from "./use-close-resume-tab";
import { useDeleteResumeTab } from "./use-delete-resume-tab";
import { useResumeTabs } from "./use-resume-tabs";
import { useTabRowScroll } from "./use-tab-row-scroll";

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
  const row = useTabRowScroll(activeId);
  const tg = useTranslations("platform.grid");
  const router = useRouter();
  const close = useCloseResumeTab();
  const deleteTab = useDeleteResumeTab();
  // It stays set while the dialog fades out, so the dialog keeps its words.
  const [target, setTarget] = useState({ id: "", title: "" });
  const [asking, setAsking] = useState(false);

  async function duplicate(id: string, title: string) {
    const copy = await duplicateTab(id, tg("copyOf", { title }));
    if (copy) await router.push(editorHref(copy.id));
    else toast.error(t("duplicateFailed"));
  }

  function askDelete(id: string, title: string) {
    setTarget({ id, title });
    setAsking(true);
  }

  return (
    <nav
      id="tour-resume-tabs"
      aria-label={t("label")}
      aria-busy={!ready}
      onWheel={scrollSideways}
      className="flex min-w-0"
    >
      <ScrollArea className="resume-tab-row min-w-0">
        {/* The padding keeps the curves of the first and the last tab inside
            the scroll box. */}
        <ul ref={row} className="isolate flex w-max gap-1 px-2.5">
          {!ready && <ResumeTabSkeleton />}
          {ready &&
            ids.map((id) => (
              <ResumeTab
                key={id}
                id={id}
                active={id === activeId}
                onClose={close}
                onDuplicate={(...copied) => void duplicate(...copied)}
                onDelete={askDelete}
              />
            ))}
        </ul>
      </ScrollArea>
      <PlatformResumeActionDelete
        resume={target}
        open={asking}
        onOpenChange={setAsking}
        onConfirm={(remove) => void deleteTab(target.id, remove)}
      />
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
