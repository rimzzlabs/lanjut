import { Skeleton } from "@lanjut/ui/components/skeleton";
import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";
import type { EditorTab } from "@/lib/store";

const TAB_WIDTHS: Record<EditorTab, string> = {
  content: "w-14",
  layout: "w-12",
  styling: "w-12",
  document: "w-17",
};

interface EditorSidebarSkeletonProps {
  tabs: ReadonlyArray<EditorTab>;
  children?: ReactNode;
}

/** The tabs of a side panel, over what its first one holds. */
export function EditorSidebarSkeleton(props: EditorSidebarSkeletonProps) {
  return (
    <div className="grid h-full grid-rows-[auto_minmax(0,1fr)]">
      <div className="flex h-10 items-center border-b">
        {props.tabs.map((tab) => (
          <div key={tab} className="flex flex-1 justify-center">
            <Skeleton className={cn("h-4", TAB_WIDTHS[tab])} />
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
