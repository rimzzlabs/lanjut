import { Skeleton } from "@lanjut/ui/components/skeleton";
import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";

const TAB_LABELS = [
  { id: "content", width: "w-14" },
  { id: "layout", width: "w-12" },
  { id: "styling", width: "w-12" },
  { id: "document", width: "w-17" },
];

/** The side panel's tabs, over what the first one holds. */
export function EditorSidebarSkeleton(props: { children: ReactNode }) {
  return (
    <div className="grid h-full grid-rows-[auto_minmax(0,1fr)]">
      <div className="flex h-10 items-center border-b">
        {TAB_LABELS.map((tab) => (
          <div key={tab.id} className="flex flex-1 justify-center">
            <Skeleton className={cn("h-4", tab.width)} />
          </div>
        ))}
      </div>

      <div className="min-h-0 overflow-clip">{props.children}</div>
    </div>
  );
}

export function EditorIconButtonSkeleton() {
  return (
    <div className="grid size-8 place-items-center">
      <Skeleton className="size-4" />
    </div>
  );
}
