import type { SectionType } from "@lanjut/resume/types";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuSeparator,
} from "@lanjut/ui/components/dropdown-menu";
import { O } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { type EntryAddress, entryPlace, readPageLine } from "@/lib/page-text";
import { MonthYearMenuColumns } from "../month-year-menu/month-year-menu-columns";
import { PRESENT_DATE } from "../month-year-menu/month-year-menu-data";
import { buildMenuAnchor } from "./page-anchor";
import type { PageFieldPanelProps } from "./page-field-panel";
import { usePaperScrollLock } from "./use-paper-scroll-lock";

interface PageDateMenuProps extends PageFieldPanelProps {
  address: EntryAddress;
}

const PRESENT_LABELS = {
  experience: "experience.present",
  internship: "internship.present",
  projects: "projects.present",
  organizations: "organizations.present",
  education: "education.present",
  custom: "custom.present",
} as const satisfies Partial<Record<SectionType, string>>;

function usePresentLabel(address: EntryAddress): string {
  const t = useTranslations("editor");
  const type = useOpenState((state) => {
    if (!state.open) return undefined;
    return O.toUndefined(
      O.map(entryPlace(state.open, address), (found) => found.section.type),
    );
  });
  const key = PRESENT_LABELS[type as keyof typeof PRESENT_LABELS];
  return key ? t(key) : t("dateRange.present");
}

/**
 * The month and year menu of the side panel at the date that the person
 * clicked. It stays open, so the month and the year take one visit.
 */
export function PageDateMenu(props: PageDateMenuProps) {
  const { address } = props;
  const t = useTranslations("editor.dateRange");
  const [open, setOpen] = useState(true);
  const [anchor] = useState(() => buildMenuAnchor(props.find));
  usePaperScrollLock(open, props.find);
  const { writeText } = useOpenDocument();
  const presentLabel = usePresentLabel(address);
  const value = useOpenState((state) => {
    if (!state.open) return "";
    return O.getWithDefault(readPageLine(state.open, address), "");
  });
  const isPresent = value === PRESENT_DATE;
  const write = (date: string) => {
    writeText({ address, value: date });
  };

  return (
    <DropdownMenu
      open={open}
      onOpenChange={setOpen}
      onOpenChangeComplete={(isOpen) => {
        if (!isOpen) props.onEnd();
      }}
    >
      <DropdownMenuContent
        anchor={anchor}
        align="end"
        className="w-auto overflow-hidden p-0"
        aria-label={props.target.label}
        finalFocus={() => props.find() ?? true}
      >
        {address.field === "endDate" && (
          <>
            <DropdownMenuGroup className="p-1" aria-label={t("endDate")}>
              <DropdownMenuCheckboxItem
                checked={isPresent}
                onCheckedChange={(checked) =>
                  write(checked ? PRESENT_DATE : "")
                }
              >
                {presentLabel}
              </DropdownMenuCheckboxItem>
            </DropdownMenuGroup>
            <DropdownMenuSeparator className="m-0" />
          </>
        )}
        <MonthYearMenuColumns
          value={isPresent ? "" : value}
          onChange={write}
          monthLabel={t("month")}
          yearLabel={t("year")}
        />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
