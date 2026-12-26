import { FieldLegend } from "@lanjut/ui/components/field";
import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";

/** A form section's heading, set in the brand face so it outranks the field labels. */
export function TrackerSectionLegend(props: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <FieldLegend
      className={cn(
        "font-brand text-base font-bold tracking-[-0.01em]",
        props.className,
      )}
    >
      {props.children}
    </FieldLegend>
  );
}
