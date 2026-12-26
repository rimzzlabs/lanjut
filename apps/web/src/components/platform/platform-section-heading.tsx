import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";

/** The heading of one section of a library or template page. */
export function PlatformSectionHeading(props: {
  id: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <h2
      id={props.id}
      className={cn(
        "flex items-center gap-2 font-brand text-base font-bold tracking-[-0.015em]",
        props.className,
      )}
    >
      {props.children}
    </h2>
  );
}
