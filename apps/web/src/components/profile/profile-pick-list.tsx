import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";

/** Rows that show before the list scrolls. Each row is `h-14`. */
const VISIBLE_ROWS = 4;

interface ProfilePickListProps {
  count: number;
  children: ReactNode;
}

/** The boxed list of `ProfilePickRow`s. Past four rows it scrolls. */
export function ProfilePickList(props: ProfilePickListProps) {
  return (
    <ScrollArea
      className={cn("rounded-lg border", props.count > VISIBLE_ROWS && "h-60")}
    >
      <ul className="flex flex-col divide-y">{props.children}</ul>
    </ScrollArea>
  );
}
