import { FieldLegend } from "@lanjut/ui/components/field";
import type { ReactNode } from "react";

/** A group heading inside a tab: quiet, so the fields stay the focus. */
export function TrackerSectionLegend(props: { children: ReactNode }) {
  return (
    <FieldLegend variant="label" className="mb-3 text-muted-foreground">
      {props.children}
    </FieldLegend>
  );
}
