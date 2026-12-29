import { cn } from "@lanjut/ui/lib/utils";
import { O, S } from "@mobily/ts-belt";
import { type ReactNode, use } from "react";
import { useTranslations } from "use-intl";
import {
  hasPlaceholder,
  isMenuPart,
  type PagePart,
  type PageTextPlace,
  pageTextAddress,
  pageTextId,
} from "@/lib/page-text";
import { PrintedField, type ResumeFieldProps } from "../resume-field";
import { PageMenuAdd, PageMenuButton } from "./page-menu-button";
import { PageName } from "./page-name";
import {
  PAGE_TEXT_HINT_ID,
  PageTextBlockContext,
  type PageTextPage,
  PageTextPageContext,
  PageTextStopContext,
  type PageTextTarget,
} from "./page-text-context";
import { PageText } from "./page-text-slot";
import { usePageTextWords } from "./use-page-text-label";

/**
 * The parts that open a popover. The page prints another form of their value,
 * such as two fields in one text, so the person edits the stored fields.
 */
const POPOVER_PARTS: ReadonlySet<PagePart> = new Set(["contact"]);

/** Whether the page prints nothing. A held line counts as nothing too. */
function isBlank(children: ReactNode): boolean {
  const printed = S.replaceByRe(String(children ?? ""), /\u200b/g, "");
  return S.isEmpty(S.trim(printed));
}

/** A plain text of the page, or a value that opens a popover. */
export function PageFieldSlot(props: ResumeFieldProps) {
  const page = use(PageTextPageContext);
  const blockId = use(PageTextBlockContext);
  const words = usePageTextWords();
  if (props.part === "name" && page) return <PageName page={page} />;
  const place: PageTextPlace = {
    blockId,
    part: props.part,
    itemId: props.itemId,
  };
  const address = page ? pageTextAddress(page.resume, place) : O.None;

  if (!page || O.isNone(address)) return <PrintedField {...props} />;

  const id = pageTextId(place);
  const isMenu = isMenuPart(props.part);
  const { kind, label } = words(page.resume, place, address);
  const placeholder = hasPlaceholder(props.part) ? kind : undefined;
  const target = { id, place, address, label, placeholder };
  if (!isMenu && page.open?.id !== id && isBlank(props.children)) {
    if (!placeholder) return <PrintedField {...props} />;
    return (
      <PageText
        page={page}
        target={target}
        className=""
        isLine
        ghost={placeholder}
      />
    );
  }
  if (isMenu) {
    const value = String(props.children ?? "");
    const Button = isBlank(value) ? PageMenuAdd : PageMenuButton;
    return <Button page={page} target={target} value={value} />;
  }
  // A link on this page is text to edit, so it keeps only its look.
  const className = cn(props.href && ["resume-link", props.className]);

  if (POPOVER_PARTS.has(props.part)) {
    return (
      <PageFieldButton page={page} target={target} className={className}>
        {props.children}
      </PageFieldButton>
    );
  }
  return (
    <PageText page={page} target={target} className={className} isLine>
      {props.children}
    </PageText>
  );
}

interface PageFieldButtonProps {
  page: PageTextPage;
  target: PageTextTarget;
  className: string;
  children?: ReactNode;
}

/** A printed value as a button. It stays in the line, so no text moves. */
function PageFieldButton(props: PageFieldButtonProps) {
  const { page, target } = props;
  const t = useTranslations("editor.pageText");
  const stopId = use(PageTextStopContext);
  const value = String(props.children ?? "");
  const open = (byPointer: boolean) => page.openField(target, byPointer);

  return (
    // biome-ignore lint/a11y/useSemanticElements: a button cannot break over two lines of text.
    <span
      role="button"
      tabIndex={stopId === target.id ? 0 : -1}
      aria-describedby={PAGE_TEXT_HINT_ID}
      data-page-text={target.id}
      data-quiet={page.quietId === target.id || undefined}
      aria-haspopup="dialog"
      aria-expanded={page.fieldId === target.id}
      aria-label={
        value ? t("value", { label: target.label, value }) : target.label
      }
      className={cn(props.className, "page-field")}
      // A screen reader clicks with no pointer, and that has no detail.
      onClick={(event) => open(event.detail > 0)}
      onKeyDown={(event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        open(false);
      }}
    >
      {props.children}
    </span>
  );
}
