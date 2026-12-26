import { Skeleton } from "@lanjut/ui/components/skeleton";
import { PlatformPageScroll } from "@/components/platform/platform-page-scroll";
import { TrackerHeader } from "./tracker-header";

const ROW_KEYS = ["a", "b", "c"];

/** The tracker while its code loads: the real header over loading rows. */
export function TrackerSkeleton() {
  return (
    <PlatformPageScroll>
      <TrackerHeader />
      <TrackerListSkeleton />
    </PlatformPageScroll>
  );
}

/** The list while the applications load, in the shape of its rows. */
export function TrackerListSkeleton() {
  return (
    <ul className="flex flex-col gap-3">
      {ROW_KEYS.map((key) => (
        <li
          key={key}
          className="flex items-center gap-4 rounded-xl border bg-card p-4"
        >
          <div className="flex flex-1 flex-col gap-1.5">
            <Skeleton className="h-4 w-1/3" />
            <Skeleton className="h-3 w-1/2" />
          </div>
          <Skeleton className="h-5 w-16 rounded-full" />
        </li>
      ))}
    </ul>
  );
}
