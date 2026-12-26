import { Skeleton } from "@lanjut/ui/components/skeleton";
import { useTranslations } from "use-intl";
import { PlatformPageScroll } from "@/components/platform/platform-page-scroll";
import { TrackerToolbar } from "./tracker-toolbar";

const CARD_KEYS = ["a", "b", "c", "d"];

/** The tracker while its code loads: the real toolbar, waiting, over loading cards. */
export function TrackerSkeleton() {
  const t = useTranslations("tracker");

  return (
    <PlatformPageScroll>
      <h1 className="sr-only">{t("title")}</h1>
      <div className="flex flex-col gap-6">
        <TrackerToolbar />
        <TrackerListSkeleton />
      </div>
    </PlatformPageScroll>
  );
}

/** The cards while the applications load, in the shape they take. */
export function TrackerListSkeleton() {
  return (
    <ul className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,26rem),1fr))] gap-3">
      {CARD_KEYS.map((key) => (
        <li
          key={key}
          className="flex flex-col gap-5 rounded-2xl bg-card p-5 ring-1 ring-foreground/8"
        >
          <div className="flex items-center gap-3">
            <Skeleton className="size-9 rounded-lg" />
            <Skeleton className="h-4 w-24" />
          </div>
          <div className="flex flex-col gap-2">
            <Skeleton className="h-6 w-2/3" />
            <Skeleton className="h-4 w-1/3" />
          </div>
          <div className="flex items-center gap-3">
            <Skeleton className="h-1.5 w-24 rounded-full" />
            <Skeleton className="h-4 w-32" />
          </div>
        </li>
      ))}
    </ul>
  );
}
