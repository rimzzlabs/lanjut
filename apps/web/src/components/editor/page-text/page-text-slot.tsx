import { cn } from "@lanjut/ui/lib/utils";
import { O } from "@mobily/ts-belt";
import {
  type KeyboardEvent,
  type MouseEvent,
  use,
  useLayoutEffect,
  useRef,
} from "react";
import { useTranslations } from "use-intl";
import {
  type PageTextAddress,
  type PageTextName,
  pageTextAddress,
  pageTextName,
} from "@/lib/page-text";
import type { TextRange } from "@/lib/page-text-document";
import type { ResumeTextSlotProps } from "../resume-rich-text";
import {
  PageTextBlockContext,
  type PageTextPage,
  PageTextPageContext,
  type PageTextView,
} from "./page-text-context";
import { pointedRange, selectedRange } from "./page-text-range";

/** A hand moves a little during a click. More than this is a drag. */
const CLICK_SLOP_PX = 4;

/** A text of the résumé page: its editor while it is in use, its print otherwise. */
export function PageTextSlot(props: ResumeTextSlotProps) {
  const page = use(PageTextPageContext);
  const blockId = use(PageTextBlockContext);
  const address = page ? pageTextAddress(page.resume, blockId) : O.None;

  if (!page || O.isNone(address)) {
    return <div className={props.className}>{props.children}</div>;
  }
  if (page.open?.blockId === blockId) {
    return <PageTextHost view={page.open.view} />;
  }
  return (
    <PageTextBox {...props} page={page} blockId={blockId} address={address} />
  );
}

/**
 * Holds the editor's own element, which lives outside React. When the block
 * moves to another page, a new host takes the same element over, so the text,
 * the selection, and the undo keys go along.
 */
function PageTextHost(props: { view: PageTextView }) {
  const { view } = props;
  const ref = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const host = ref.current;
    host?.append(view.dom);
    view.placed();
    return () => {
      // A block that leaves a page stays there for its exit, after the new
      // host took the element.
      if (view.dom.parentNode === host) view.dom.remove();
    };
  }, [view]);

  return <div ref={ref} className="contents" />;
}

function usePageTextLabel(name: PageTextName): string {
  const t = useTranslations("editor.pageText");
  const { kind, subject } = name;
  if (kind === "summary") return t("summary");
  if (kind === "custom") return subject || t("custom");
  return subject ? t(`${kind}Of`, { subject }) : t(kind);
}

interface PageTextBoxProps extends ResumeTextSlotProps {
  page: PageTextPage;
  blockId: string;
  address: PageTextAddress;
}

/**
 * The printed text as a text box that opens on a click or on focus. A press
 * selects like on any page, and the editor takes the selection over when the
 * press ends, so a drag selects at once.
 */
function PageTextBox(props: PageTextBoxProps) {
  const { page, blockId } = props;
  const label = usePageTextLabel(pageTextName(page.resume, props.address));
  const ref = useRef<HTMLDivElement>(null);
  const pressing = useRef(false);
  const pressedAt = useRef({ x: 0, y: 0 });
  const resting = page.restingId === blockId;

  // Focus belongs to the browser.
  useLayoutEffect(() => {
    if (resting) ref.current?.focus({ preventScroll: true });
  }, [resting]);

  const open = (range: TextRange | null) => {
    page.start({
      blockId,
      address: props.address,
      label,
      className: props.className,
      range,
      viewport:
        ref.current?.closest<HTMLElement>(
          '[data-slot="scroll-area-viewport"]',
        ) ?? null,
    });
  };

  const onMouseDown = (event: MouseEvent<HTMLDivElement>) => {
    pressing.current = true;
    pressedAt.current = { x: event.clientX, y: event.clientY };
    const release = () => {
      pressing.current = false;
    };
    window.addEventListener("mouseup", release, { once: true });
  };

  const onClick = (event: MouseEvent<HTMLDivElement>) => {
    // A link in the text is edited here, not opened.
    event.preventDefault();
    const box = event.currentTarget;
    const at = { x: event.clientX, y: event.clientY };
    // A browser sets no caret for a click on a link, and it can keep an older
    // selection, so there the pointer tells the place.
    const onLink =
      event.target instanceof Element && event.target.closest("a") !== null;
    const isDrag =
      Math.hypot(at.x - pressedAt.current.x, at.y - pressedAt.current.y) >
      CLICK_SLOP_PX;
    if (onLink && !isDrag && !event.shiftKey) {
      open(pointedRange(box, at));
      return;
    }
    const range = selectedRange(box);
    if (range !== "across") open(range ?? pointedRange(box, at));
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    open(null);
  };

  return (
    // biome-ignore lint/a11y/useSemanticElements: a textarea cannot print bold, links, and lists.
    <div
      ref={ref}
      role="textbox"
      aria-multiline
      aria-label={label}
      tabIndex={0}
      className={cn(
        props.className,
        "cursor-text rounded-xs outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 [&_a]:cursor-text",
      )}
      onMouseDown={onMouseDown}
      onClick={onClick}
      onAuxClick={(event) => event.preventDefault()}
      onKeyDown={onKeyDown}
      onFocus={() => {
        if (!pressing.current && !resting) open(null);
      }}
      onBlur={page.endRest}
    >
      {props.children}
    </div>
  );
}
