import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import type { ReactNode } from "react";
import { PAGE_SCROLL_ID } from "@/lib/page-scroll";

/**
 * The scroll region of a library or template page. The shell holds the page in
 * a fixed-height grid track, so the navbar stays put and the rounded panel
 * clips the content. The column fills at least the panel, so a part can
 * keep to the bottom with `mt-auto`.
 */
export function PlatformPageScroll(props: { children: ReactNode }) {
  return (
    <ScrollArea id={PAGE_SCROLL_ID} className="min-h-0">
      <div className="flex min-h-full w-full flex-col gap-8 p-4 md:p-6 lg:p-8">
        {props.children}
      </div>
    </ScrollArea>
  );
}
