import {
  Popover,
  PopoverContent,
  PopoverTitle,
} from "@lanjut/ui/components/popover";
import { O } from "@mobily/ts-belt";
import { useRef, useState } from "react";
import {
  DayCalendar,
  focusedDay,
} from "@/components/letter/editor/day-calendar";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { readPageLine } from "@/lib/page-text";
import { buildMenuAnchor } from "./page-anchor";
import type { PageFieldPanelProps } from "./page-field-panel";
import { usePaperScrollLock } from "./use-paper-scroll-lock";

/** The calendar at the date of the letter. A day closes it. */
export function PageDayPicker(props: PageFieldPanelProps) {
  const { address, label } = props.target;
  const [open, setOpen] = useState(true);
  const [anchor] = useState(() => buildMenuAnchor(props.find));
  const contentRef = useRef<HTMLDivElement>(null);
  usePaperScrollLock(open, props.find);
  const { writeText } = useOpenDocument();
  const value = useOpenState((state) => {
    if (!state.open) return "";
    return O.getWithDefault(readPageLine(state.open, address), "");
  });

  return (
    <Popover
      modal
      open={open}
      onOpenChange={setOpen}
      onOpenChangeComplete={(isOpen) => {
        if (!isOpen) props.onEnd();
      }}
    >
      <PopoverContent
        ref={contentRef}
        anchor={anchor}
        align="end"
        className="w-auto gap-0 p-0"
        initialFocus={() => focusedDay(contentRef.current)}
        finalFocus={() => props.find() ?? true}
      >
        <PopoverTitle className="sr-only">{label}</PopoverTitle>
        <DayCalendar
          value={value}
          onChange={(day) => {
            writeText({ address, value: day });
            setOpen(false);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
