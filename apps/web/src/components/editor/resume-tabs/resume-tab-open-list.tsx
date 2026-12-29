import { Button, buttonVariants } from "@lanjut/ui/components/button";
import {
  DropdownMenuGroup,
  DropdownMenuSeparator,
} from "@lanjut/ui/components/dropdown-menu";
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
} from "@lanjut/ui/components/input-group";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { cn } from "@lanjut/ui/lib/utils";
import { A, O, pipe, S } from "@mobily/ts-belt";
import {
  FileTextIcon,
  MagnifyingGlassIcon,
  PlusIcon,
} from "@phosphor-icons/react";
import { type KeyboardEvent, type MouseEvent, useState } from "react";
import { useFormatter, useLocale, useTranslations } from "use-intl";
import { TruncatedLabel } from "@/components/shared/truncated-label";
import { useProfileResumes } from "@/hooks/use-profile-resumes";
import { Link } from "@/i18n/navigation";
import {
  type OpenListItem,
  openList,
  rowAfterKey,
} from "@/lib/resume-open-list";
import { editorHref } from "@/lib/routes";
import { useResumeTabs } from "./use-resume-tabs";

/** The search field and the rows, in the order that the arrow keys take. */
const STOP = "[data-open-list-stop]";

// A row of the tab menu: one inset, and a fill for hover and focus.
const ROW =
  "h-8 w-full justify-start gap-2 rounded-sm border-0 px-2 font-normal hover:bg-accent active:not-aria-[haspopup]:translate-y-0 focus-visible:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset dark:hover:bg-accent";

// Two lines make 44px. The icon keeps the center line of the title.
const RESUME_ROW = "h-auto items-start py-1";

const NOTE = "px-2 py-1.5 text-sm text-muted-foreground";

interface ResumeTabOpenListProps {
  onCreate: () => void;
  /** A résumé was picked. Its link does the move. */
  onPick: (id: string) => void;
}

/**
 * What the "+" offers: a new résumé, and the saved ones that have no tab. The
 * groups and the separators are the ones of the menus, so both look the same.
 * The rest is no menu, because a menu holds no search field.
 */
export function ResumeTabOpenList(props: ResumeTabOpenListProps) {
  const t = useTranslations("editor.resumeTabs");
  const resumes = useProfileResumes();
  const { ready, ids, activeId } = useResumeTabs();
  const [query, setQuery] = useState("");
  const list = openList({ resumes, tabs: ids, query });

  function onKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.nativeEvent.isComposing) return;
    const stops = Array.from(
      event.currentTarget.querySelectorAll<HTMLElement>(STOP),
    );
    const current = stops.indexOf(event.target as HTMLElement);
    const next = rowAfterKey(event.key, current, A.length(stops));
    if (next === null) return;
    event.preventDefault();
    pipe(
      A.get(stops, next),
      O.tap((stop) => stop.focus()),
    );
  }

  // Enter in the search field opens the first match.
  function onSearchKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
    if (S.isEmpty(S.trim(query))) return;
    event.preventDefault();
    event.currentTarget
      .closest("[data-open-list]")
      ?.querySelector<HTMLElement>("a")
      ?.click();
  }

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the arrow keys come from the field, the button, and the links inside it
    <div data-open-list onKeyDown={onKeyDown}>
      {ready && list.searchable && (
        <>
          <InputGroup className="h-8 border-0 shadow-none has-[>[data-align=inline-start]]:[&>input]:pl-2 has-[[data-slot=input-group-control]:focus-visible]:ring-0 dark:bg-transparent">
            <InputGroupAddon className="pl-2">
              <MagnifyingGlassIcon />
            </InputGroupAddon>
            <InputGroupInput
              data-open-list-stop
              data-open-list-search
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={onSearchKeyDown}
              placeholder={t("search")}
              aria-label={t("search")}
              autoComplete="off"
              className="[&::-webkit-search-cancel-button]:hidden"
            />
          </InputGroup>
          <DropdownMenuSeparator />
        </>
      )}

      <DropdownMenuGroup>
        <Button
          data-open-list-stop
          data-open-list-create
          variant="ghost"
          className={ROW}
          onClick={props.onCreate}
        >
          <PlusIcon className="text-muted-foreground" />
          <span className="truncate">{t("new")}</span>
        </Button>
      </DropdownMenuGroup>

      {ready && (A.isNotEmpty(list.items) || list.noMatch) && (
        <>
          <DropdownMenuSeparator />
          <DropdownMenuGroup aria-label={t("saved")}>
            {/* Five rows and a half: the cut one says that the list goes on. */}
            <ScrollArea className="*:data-[slot=scroll-area-viewport]:max-h-[min(15.125rem,calc(var(--available-height)-7rem))]">
              <ul>
                {list.items.map((item) => (
                  <ResumeTabOpenItem
                    key={item.entry.id}
                    item={item}
                    active={item.entry.id === activeId}
                    onPick={props.onPick}
                  />
                ))}
              </ul>
            </ScrollArea>
            <output className="block">
              {list.noMatch && (
                <p className={cn(NOTE, "wrap-anywhere")}>
                  {t("noMatch", { query: S.trim(query) })}
                </p>
              )}
            </output>
          </DropdownMenuGroup>
        </>
      )}
    </div>
  );
}

interface ResumeTabOpenItemProps {
  item: OpenListItem;
  active: boolean;
  onPick: (id: string) => void;
}

function ResumeTabOpenItem(props: ResumeTabOpenItemProps) {
  const { entry, open } = props.item;
  const t = useTranslations("editor.resumeTabs");

  // With a modifier the browser opens its own tab, and this list stays.
  function onClick(event: MouseEvent) {
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
      return;
    }
    // The résumé on screen needs no move, only its tab.
    if (props.active) event.preventDefault();
    props.onPick(entry.id);
  }

  return (
    <li>
      <Link
        data-open-list-stop
        href={editorHref(entry.id)}
        aria-current={props.active ? "page" : undefined}
        draggable={false}
        onClick={onClick}
        className={cn(buttonVariants({ variant: "ghost" }), ROW, RESUME_ROW)}
      >
        <FileTextIcon aria-hidden className="mt-0.5 text-muted-foreground" />
        <span className="flex min-w-0 flex-1 flex-col">
          <TruncatedLabel text={entry.title} className="leading-5" />
          <span className="truncate text-xs leading-4 text-muted-foreground">
            {open && t("isOpen")}
            {!open && <LastEdited at={entry.updatedAt} />}
          </span>
        </span>
      </Link>
    </li>
  );
}

function LastEdited(props: { at: string }) {
  const t = useTranslations("editor.resumeTabs");
  const formatter = useFormatter();
  // The narrow form of French is a bare "-28 min".
  const style = useLocale() === "fr" ? "short" : "narrow";
  const time = formatter.relativeTime(new Date(props.at), {
    now: Date.now(),
    style,
  });

  return <time dateTime={props.at}>{t("lastEdited", { time })}</time>;
}
