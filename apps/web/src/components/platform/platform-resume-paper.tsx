import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";

/**
 * A résumé page as an object: white paper with a paper's corners (3px, not a
 * UI radius), a hairline edge, and a soft shadow. Inside a `group/card` it
 * lifts on hover. In dark mode the page is dimmed a little, so white paper
 * does not glare on the dark page, and comes to full brightness on hover.
 * Width comes from the parent; the page keeps its A4 shape.
 */
export function PlatformResumePaper(props: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <div
      className={cn(
        "overflow-hidden rounded-[3px] bg-white shadow-[0_1px_2px_rgb(0_0_0/0.06),0_6px_16px_-8px_rgb(0_0_0/0.18)] ring-1 ring-black/6 transition-[translate,box-shadow] duration-(--motion-2) ease-(--ease-snappy) group-hover/card:-translate-y-1 group-hover/card:shadow-[0_2px_4px_rgb(0_0_0/0.06),0_14px_28px_-10px_rgb(0_0_0/0.28)] motion-reduce:transition-none motion-reduce:group-hover/card:translate-y-0 dark:ring-white/10",
        props.className,
      )}
    >
      {props.children}
    </div>
  );
}
