import { A, O } from "@mobily/ts-belt";
import {
  type KeyboardEvent,
  type ReactNode,
  use,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { blockStop, isStopKey } from "@/lib/page-text-stops";
import { ResumeFieldSlotContext } from "../resume-field";
import { ResumeTextSlotContext } from "../resume-rich-text";
import { PageFieldSlot } from "./page-field-slot";
import {
  PageTextBlockContext,
  type PageTextPage,
  PageTextPageContext,
  PageTextStopContext,
} from "./page-text-context";
import { PageTextSlot } from "./page-text-slot";

interface PageTextFrameProps {
  blockId: string;
  children: ReactNode;
}

/**
 * Goes around each block on a visible page. It makes the block's texts ones
 * that the person can edit. The measure layer and every other render of a
 * résumé have no frame, so their text stays plain.
 */
export function PageTextFrame(props: PageTextFrameProps) {
  const page = use(PageTextPageContext);

  return (
    <PageTextBlockContext value={props.blockId}>
      <ResumeTextSlotContext value={page ? PageTextSlot : null}>
        <ResumeFieldSlotContext value={page ? PageFieldSlot : null}>
          {page && <PageTextStops page={page}>{props.children}</PageTextStops>}
          {!page && props.children}
        </ResumeFieldSlotContext>
      </ResumeTextSlotContext>
    </PageTextBlockContext>
  );
}

function textsIn(block: HTMLElement | null): ReadonlyArray<HTMLElement> {
  if (!block) return [];
  return Array.from(block.querySelectorAll<HTMLElement>("[data-page-text]"));
}

/**
 * One Tab stop for the block. The arrow keys move between its texts while none
 * is open. Tab from an open text goes on text by text, through dates too.
 */
function PageTextStops(props: { page: PageTextPage; children: ReactNode }) {
  const { page } = props;
  const ref = useRef<HTMLDivElement>(null);
  const [stopId, setStopId] = useState<string | null>(null);

  // Only the drawn block knows its texts and their order. The state changes
  // when the stop is gone, so this settles after one more render.
  useLayoutEffect(() => {
    const ids = A.map(textsIn(ref.current), (text) => text.dataset.pageText);
    if (stopId !== null && A.includes(ids, stopId)) return;
    setStopId(O.toNullable(A.head(ids)) ?? null);
  });

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const { target } = event;
    if (event.defaultPrevented || !(target instanceof HTMLElement)) return;
    const id = target.dataset.pageText;
    // An open text has the arrow keys for its caret.
    if (!id || target.getAttribute("contenteditable") === "true") return;
    if (event.key === "Tab" && page.tabbedId.current === id) {
      const direction = event.shiftKey ? -1 : 1;
      const arrival = { caret: "start", byPointer: false } as const;
      if (page.step({ from: target, direction, arrival })) {
        event.preventDefault();
      }
      return;
    }
    const isPlain = !event.metaKey && !event.ctrlKey && !event.altKey;
    if (!isPlain || event.shiftKey || !isStopKey(event.key)) return;
    // The page does not scroll under a person who moves in it.
    event.preventDefault();
    const texts = textsIn(ref.current);
    const next = blockStop({
      key: event.key,
      count: A.length(texts),
      current: texts.indexOf(target),
    });
    O.tap(A.get(texts, next), (text) => text.focus());
  };

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: it only hears the keys of the controls in it.
    <div
      ref={ref}
      className="contents"
      onKeyDown={onKeyDown}
      onFocus={(event) => {
        const id = event.target.dataset.pageText;
        if (!id) return;
        if (page.tabbedId.current !== id) page.tabbedId.current = null;
        setStopId(id);
      }}
    >
      <PageTextStopContext value={stopId}>{props.children}</PageTextStopContext>
    </div>
  );
}
