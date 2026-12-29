import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
} from "@lanjut/ui/components/select";
import { O } from "@mobily/ts-belt";
import { useState } from "react";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { type EntryAddress, entryPlace, readPageLine } from "@/lib/page-text";
import { useLevelItems } from "../editor-sections/use-level-items";
import { buildMenuAnchor } from "./page-anchor";
import type { PageFieldPanelProps } from "./page-field-panel";
import { usePaperScrollLock } from "./use-paper-scroll-lock";

interface PageLevelMenuProps extends PageFieldPanelProps {
  address: EntryAddress;
}

/** The levels of the side panel in a list at the printed level. */
export function PageLevelMenu(props: PageLevelMenuProps) {
  const { address } = props;
  const [open, setOpen] = useState(true);
  const [anchor] = useState(() => buildMenuAnchor(props.find));
  usePaperScrollLock(open, props.find);
  const { writeText } = useOpenDocument();
  const isLanguage = useOpenState((state) => {
    if (!state.open) return false;
    return O.mapWithDefault(
      entryPlace(state.open, address),
      false,
      (found) => found.section.type === "languages",
    );
  });
  const levels = useLevelItems(isLanguage ? "languages" : "skills");
  const value = useOpenState((state) => {
    if (!state.open) return "";
    return O.getWithDefault(readPageLine(state.open, address), "");
  });

  return (
    <Select
      items={levels}
      open={open}
      value={value || null}
      onOpenChange={setOpen}
      onOpenChangeComplete={(isOpen) => {
        if (!isOpen) props.onEnd();
      }}
      onValueChange={(level) => {
        if (level) writeText({ address, value: level });
      }}
    >
      <SelectContent
        anchor={anchor}
        align="end"
        alignItemWithTrigger={false}
        aria-label={props.target.label}
        finalFocus={() => props.find() ?? true}
      >
        <SelectGroup aria-label={props.target.label}>
          {levels.map((level) => (
            <SelectItem key={level.value} value={level.value}>
              {level.label}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}
