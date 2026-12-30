import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { CaretUpIcon, FileTextIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";

/** A letter that goes past this is still fine, and a note says so. */
const PAGES_BY_INTENT = 1;

/** How many pages the letter prints. Past one page, it opens a note about that. */
export function LetterLength(props: { pages: number }) {
  const { pages } = props;
  const t = useTranslations("letter.editor");
  const isLong = pages > PAGES_BY_INTENT;

  return (
    <>
      {!isLong && (
        <span className="flex items-center gap-1.5 px-2.5 text-sm whitespace-nowrap text-muted-foreground">
          <LengthLabel pages={pages} />
        </span>
      )}
      {isLong && (
        <Popover>
          <PopoverTrigger
            render={<Button variant="ghost" size="sm" className="gap-1.5" />}
          >
            <LengthLabel pages={pages} />
            <CaretUpIcon className="text-muted-foreground @max-xl/dock:hidden" />
          </PopoverTrigger>
          <PopoverContent side="top" sideOffset={10} align="start">
            <PopoverHeader>
              <PopoverTitle>{t("pages", { count: pages })}</PopoverTitle>
              <PopoverDescription>{t("pagesHint")}</PopoverDescription>
            </PopoverHeader>
          </PopoverContent>
        </Popover>
      )}
      {/* The region stays, so a screen reader hears the note when it comes. */}
      <output className="sr-only">
        {isLong && `${t("pages", { count: pages })}. ${t("pagesHint")}`}
      </output>
    </>
  );
}

/** On a narrow desk, the number alone, as the readiness shows its percent. */
function LengthLabel(props: { pages: number }) {
  const { pages } = props;
  const t = useTranslations("letter.editor");

  return (
    <>
      <FileTextIcon aria-hidden className="size-4 @xl/dock:hidden" />
      <span aria-hidden className="tabular-nums @xl/dock:hidden">
        {pages}
      </span>
      <span className="@max-xl/dock:sr-only">
        {t("pages", { count: pages })}
      </span>
    </>
  );
}
