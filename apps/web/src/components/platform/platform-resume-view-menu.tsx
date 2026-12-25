import { RESUME_SORTS, type ResumeSort } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@lanjut/ui/components/dropdown-menu";
import {
  ArrowsDownUpIcon,
  type Icon,
  ListBulletsIcon,
  SlidersHorizontalIcon,
  SquaresFourIcon,
} from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useResumeSort } from "@/hooks/use-resume-sort";
import { type LibraryView, useLibraryViewStore } from "@/lib/store";

const SORT_LABEL_KEYS: Record<ResumeSort, string> = {
  edited: "library.sortEdited",
  name: "toolbar.sortNameAsc",
};

const LAYOUTS: ReadonlyArray<{
  value: LibraryView;
  labelKey: string;
  icon: Icon;
}> = [
  { value: "grid", labelKey: "library.viewGrid", icon: SquaresFourIcon },
  { value: "list", labelKey: "library.viewList", icon: ListBulletsIcon },
];

/**
 * How the collection shows, in one menu: the sort and the layout, each a
 * submenu. One button keeps the row short.
 */
export function PlatformResumeViewMenu() {
  const t = useTranslations("platform");
  const [sort, setSort] = useResumeSort();
  const view = useLibraryViewStore((state) => state.view);
  const setView = useLibraryViewStore((state) => state.setView);

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<Button variant="outline" className="shrink-0" />}
      >
        <SlidersHorizontalIcon data-icon="inline-start" />
        <span className="max-sm:sr-only">{t("library.view")}</span>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-auto min-w-36">
        <DropdownMenuGroup>
          <DropdownMenuSub>
            <PlatformResumeViewMenuTrigger
              icon={<ArrowsDownUpIcon />}
              label={t("library.sortBy")}
            />
            <DropdownMenuSubContent side="left" sideOffset={6}>
              <DropdownMenuRadioGroup
                value={sort}
                onValueChange={(value) => setSort(value as ResumeSort)}
              >
                {RESUME_SORTS.map((value) => (
                  <DropdownMenuRadioItem key={value} value={value}>
                    {t(SORT_LABEL_KEYS[value])}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
            </DropdownMenuSubContent>
          </DropdownMenuSub>

          <DropdownMenuSub>
            <PlatformResumeViewMenuTrigger
              icon={<SquaresFourIcon />}
              label={t("library.layout")}
            />
            <DropdownMenuSubContent side="left" sideOffset={6}>
              <DropdownMenuRadioGroup
                value={view}
                onValueChange={(value) => setView(value as LibraryView)}
              >
                {LAYOUTS.map((layout) => (
                  <DropdownMenuRadioItem
                    key={layout.value}
                    value={layout.value}
                  >
                    <layout.icon /> {t(layout.labelKey)}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
            </DropdownMenuSubContent>
          </DropdownMenuSub>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/**
 * A submenu row: its icon and name. The menu sits at the right edge of the
 * page, so the submenus open to the left, and the caret points that way.
 */
function PlatformResumeViewMenuTrigger(props: {
  icon: ReactNode;
  label: string;
}) {
  return (
    <DropdownMenuSubTrigger className="[&>svg:last-child]:rotate-180">
      {props.icon}
      {props.label}
    </DropdownMenuSubTrigger>
  );
}
