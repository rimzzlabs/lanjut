import { cn } from "@lanjut/ui/lib/utils";
import { O } from "@mobily/ts-belt";
import {
  type KeyboardEvent,
  type MouseEvent,
  type ReactNode,
  use,
  useLayoutEffect,
  useRef,
} from "react";
import { flushSync } from "react-dom";
import { pageTextAddress, pageTextId } from "@/lib/page-text";
import type { ResumeTextSlotProps } from "../resume-rich-text";
import {
  PAGE_TEXT_HINT_ID,
  PageTextBlockContext,
  type PageTextPage,
  PageTextPageContext,
  type PageTextRequest,
  PageTextStopContext,
  type PageTextTarget,
  type PageTextView,
} from "./page-text-context";
import { pointedRange, selectedRange } from "./page-text-range";
import { usePageTextWords } from "./use-page-text-label";

/** A hand moves a little during a click. More than this is a drag. */
const CLICK_SLOP_PX = 4;

export const REST_RING =
  "rounded-xs outline-none not-data-quiet:focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2";

/** A rich text of the page: its editor while it is in use, its print otherwise. */
export function PageTextSlot(props: ResumeTextSlotProps) {
  const page = use(PageTextPageContext);
  const blockId = use(PageTextBlockContext);
  const words = usePageTextWords();
  const place = { blockId, part: "body" } as const;
  const address = page ? pageTextAddress(page.resume, place) : O.None;

  if (!page || O.isNone(address)) {
    return <div className={props.className}>{props.children}</div>;
  }
  const { label } = words(page.resume, place, address);
  return (
    <PageText
      page={page}
      target={{ id: pageTextId(place), place, address, label }}
      className={props.className}
      isLine={false}
    >
      {props.children}
    </PageText>
  );
}

interface PageTextProps {
  page: PageTextPage;
  target: PageTextTarget;
  className: string;
  isLine: boolean;
  /** The placeholder of an empty text. */
  ghost?: string;
  children?: ReactNode;
}

/** A text that the person types in, rich or plain. */
export function PageText(props: PageTextProps) {
  const { open } = props.page;
  if (open?.id === props.target.id) return <PageTextHost view={open.view} />;
  return <PageTextBox {...props} />;
}

/**
 * Holds the editor's own element, which lives outside React. When the block
 * moves to another page, a new host takes the same element over, so the text,
 * the selection, and the undo keys go along.
 */
function PageTextHost(props: { view: PageTextView }) {
  const { view } = props;
  const ref = useRef<HTMLSpanElement>(null);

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

  return <span ref={ref} className="contents" />;
}

/** A key that puts a character in a text. */
function isTyping(event: KeyboardEvent): boolean {
  if (event.metaKey || event.ctrlKey || event.altKey) return false;
  return event.key.length === 1;
}

/**
 * The printed text as a text box. A click, Enter, or the first character opens
 * it. A press selects like on any page, and the editor takes the selection
 * over when the press ends, so a drag selects at once.
 */
function PageTextBox(props: PageTextProps) {
  const { page, target, isLine, ghost } = props;
  const isEmpty = ghost !== undefined;
  const stopId = use(PageTextStopContext);
  const ref = useRef<HTMLElement>(null);
  const pressedAt = useRef({ x: 0, y: 0 });
  const resting = page.restingId === target.id;

  // Focus belongs to the browser.
  useLayoutEffect(() => {
    if (resting) ref.current?.focus({ preventScroll: true });
  }, [resting]);

  const open = (range: PageTextRequest["range"], byPointer = false) => {
    page.start({
      ...target,
      isLine,
      className: props.className,
      range,
      byPointer,
      viewport:
        ref.current?.closest<HTMLElement>(
          '[data-slot="scroll-area-viewport"]',
        ) ?? null,
    });
  };

  const onClick = (event: MouseEvent<HTMLElement>) => {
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
      open(pointedRange(box, at), true);
      return;
    }
    const range = selectedRange(box);
    if (range !== "across") open(range ?? pointedRange(box, at), true);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Enter") {
      event.preventDefault();
      open(null);
      return;
    }
    // The editor takes the focus before the browser writes the character, so
    // the character goes into the text.
    if (isTyping(event)) flushSync(() => open("end"));
  };

  const Box = isLine ? "span" : "div";
  return (
    // biome-ignore lint/a11y/useSemanticElements: a textarea cannot print bold, links, and lists, or stand in a line.
    <Box
      ref={ref as never}
      role="textbox"
      aria-multiline={isLine ? undefined : true}
      aria-label={target.label}
      data-page-text={target.id}
      data-placeholder={ghost}
      aria-placeholder={ghost}
      aria-describedby={PAGE_TEXT_HINT_ID}
      data-quiet={page.quietId === target.id || undefined}
      tabIndex={stopId === target.id ? 0 : -1}
      className={cn(
        props.className,
        REST_RING,
        isEmpty && "page-text-empty",
        "cursor-text [&_a]:cursor-text",
      )}
      onMouseDown={(event) => {
        pressedAt.current = { x: event.clientX, y: event.clientY };
        if (!isEmpty) return;
        // The press ends the visit that shows this placeholder, so it opens now.
        event.preventDefault();
        open(null, true);
      }}
      onClick={onClick}
      onAuxClick={(event) => event.preventDefault()}
      onKeyDown={onKeyDown}
      onFocus={() => {
        const arrival = page.opensOnFocus.current;
        if (!arrival) return;
        open(arrival.caret === "end" ? "end" : null, arrival.byPointer);
      }}
      onBlur={page.endRest}
    >
      {props.children}
    </Box>
  );
}
