import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { cn } from "@lanjut/ui/lib/utils";
import { O, S } from "@mobily/ts-belt";
import { PlusIcon } from "@phosphor-icons/react";
import { type ComponentProps, use } from "react";
import { useTranslations } from "use-intl";
import {
  type PagePart,
  type PageTextPlace,
  pageTextAddress,
  readPageLine,
} from "@/lib/page-text";
import {
  PAGE_TEXT_HINT_ID,
  type PageTextPage,
  PageTextStopContext,
  type PageTextTarget,
} from "./page-text-context";

/** What each part opens, for a screen reader. A date of a résumé opens a menu. */
const POPUPS: Partial<Record<PagePart, "listbox" | "dialog">> = {
  level: "listbox",
  letterDate: "dialog",
};

interface PageMenuButtonProps {
  page: PageTextPage;
  target: PageTextTarget;
  /** The printed value. Empty when the entry has none. */
  value: string;
}

function isDateEmpty(
  page: PageTextPage,
  place: PageTextPlace,
  part: "startDate" | "endDate",
): boolean {
  const { document } = page;
  const date = O.flatMap(
    pageTextAddress(document, { ...place, part }),
    (found) => readPageLine(document, found),
  );
  return S.isEmpty(S.trim(O.getWithDefault(date, "")));
}

/** The attributes of a value that opens a list, printed or not. */
function useMenuButton(props: PageMenuButtonProps, shown: string) {
  const { page, target } = props;
  const t = useTranslations("editor.pageText");
  const stopId = use(PageTextStopContext);
  const open = (byPointer: boolean) => page.openField(target, byPointer);

  return {
    role: "button",
    tabIndex: stopId === target.id ? 0 : -1,
    "aria-describedby": PAGE_TEXT_HINT_ID,
    "data-page-text": target.id,
    "data-quiet": page.quietId === target.id || undefined,
    "aria-haspopup": POPUPS[target.place.part] ?? "menu",
    "aria-expanded": page.fieldId === target.id,
    "aria-label": t("value", { label: target.label, value: shown }),
    // A screen reader clicks with no pointer, and that has no detail.
    onClick: (event) => open(event.detail > 0),
    onKeyDown: (event) => {
      if (!["Enter", " ", "ArrowDown"].includes(event.key)) return;
      event.preventDefault();
      open(false);
    },
  } satisfies ComponentProps<"span"> & Record<`data-${string}`, unknown>;
}

/** A printed date or level. Under the pointer it looks like a dropdown. */
export function PageMenuButton(props: PageMenuButtonProps) {
  const button = useMenuButton(props, props.value);
  return (
    <span
      {...button}
      className={cn(
        "page-field page-field-menu",
        // The separator stands after a start date, and the person reads it.
        props.target.place.part === "startDate" && "page-field-menu-before",
      )}
    >
      {props.value}
    </span>
  );
}

/** Stands in the line of a letter that has no date, on screen only. */
export function PageDayAdd(props: PageMenuButtonProps) {
  const t = useTranslations("editor.pageText");
  const label = t("addDate");
  const button = useMenuButton(props, label);

  return (
    <span {...button} className="page-field text-neutral-500">
      {label}
    </span>
  );
}

/**
 * Adds a date or a level that the entry does not have. It is on screen only,
 * takes no room, and shows while the person is at the entry.
 */
export function PageMenuAdd(props: PageMenuButtonProps) {
  const { page, target } = props;
  const { place } = target;
  const t = useTranslations("editor.pageText");
  const isEnd = place.part === "endDate";
  const hasNoStart =
    place.part !== "level" && isDateEmpty(page, place, "startDate");
  const hasNoDates = hasNoStart && isDateEmpty(page, place, "endDate");
  const label = addLabel();
  const button = useMenuButton(props, label);

  function addLabel(): string {
    if (place.part === "level") return t("addLevel");
    if (hasNoDates) return t("addDate");
    return isEnd ? t("addEndDate") : t("addStartDate");
  }

  // One control adds the first date of an entry that has none.
  if (isEnd && hasNoDates && page.fieldId !== target.id) return null;

  if (isEnd) {
    return (
      <span className="relative">
        <Tooltip>
          <TooltipTrigger
            render={
              <span {...button} className="page-field-add left-full px-0.5" />
            }
          >
            <PlusIcon aria-hidden className="size-[1em]" />
          </TooltipTrigger>
          <TooltipContent>{label}</TooltipContent>
        </Tooltip>
      </span>
    );
  }
  return (
    <span className="relative">
      <span
        {...button}
        className={cn(
          "page-field-add",
          place.part === "level" ? "left-full ml-2" : "right-0",
        )}
      >
        <PlusIcon aria-hidden className="size-[1em]" />
        {label}
      </span>
    </span>
  );
}
