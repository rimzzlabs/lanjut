import { A, O, pipe, R } from "@mobily/ts-belt";
import type { EditorView } from "@tiptap/pm/view";
import type { Editor } from "@tiptap/react";
import { useEffect, useRef } from "react";
import { type CaretBox, caretBox, caretSide } from "@/lib/page-caret";

/** Longer than the motion of a block on the page, which carries the caret. */
const FOLLOW_MS = 500;

/** Whether a browser shows a caret now: none for a selection or a lost focus. */
function hasCaret(view: EditorView): boolean {
  if (!view.dom.isConnected || !document.hasFocus()) return false;
  // The browser moves its own caret inside a composition.
  return view.hasFocus() && view.state.selection.empty && !view.composing;
}

function pageScale(element: Element): number {
  const page = element.closest<HTMLElement>('[data-slot="resume-page"]');
  if (!page?.offsetWidth) return 1;
  return page.getBoundingClientRect().width / page.offsetWidth || 1;
}

function measure(
  view: EditorView,
  paper: HTMLElement,
  side: -1 | 1,
): O.Option<CaretBox> {
  const { head } = view.state.selection;
  const measured = R.fromExecution(() => {
    const { node } = view.domAtPos(head);
    const element = node instanceof Element ? node : node.parentElement;
    return {
      line: view.coordsAtPos(head, side),
      fontSize:
        Number.parseFloat(getComputedStyle(element ?? view.dom).fontSize) *
        pageScale(view.dom),
      origin: paper.getBoundingClientRect(),
    };
  });
  return pipe(R.toOption(measured), O.flatMap(caretBox));
}

/** Which of the two lines at a wrap the person pressed on. */
function pressedSide(view: EditorView, y: number): -1 | 1 {
  const { head } = view.state.selection;
  const next = view.coordsAtPos(head, 1);
  return view.coordsAtPos(head, -1).top < next.top && y < next.top ? -1 : 1;
}

/** Keeps the drawn caret on the editor's. Returns the way to stop it. */
function followCaret(editor: Editor, caret: HTMLElement): () => void {
  const { view } = editor;
  const paper = caret.parentElement ?? document.body;
  let side: -1 | 1 = 1;
  let pressedAt: number | null = null;
  let frame = 0;
  let until = 0;

  const draw = () => {
    if (pressedAt !== null && hasCaret(view)) {
      side = pressedSide(view, pressedAt);
    }
    const box = hasCaret(view) ? measure(view, paper, side) : O.None;
    caret.hidden = O.isNone(box);
    // The native caret, in the same color, shows whenever this one does not.
    view.dom.toggleAttribute("data-caret-drawn", O.isSome(box));
    O.tap(box, (at) => {
      caret.style.transform = `translate(${at.x}px, ${at.y}px)`;
      caret.style.height = `${at.height}px`;
    });
  };

  const tick = () => {
    draw();
    frame = performance.now() < until ? requestAnimationFrame(tick) : 0;
  };

  const follow = () => {
    until = performance.now() + FOLLOW_MS;
    if (frame === 0) frame = requestAnimationFrame(tick);
    draw();
  };

  /** Solid at once, as after each key press in a browser. */
  const restart = () => {
    A.forEach(caret.getAnimations?.() ?? [], (blink) => {
      blink.currentTime = 0;
    });
    follow();
  };

  const onKeyDown = (event: KeyboardEvent) => {
    pressedAt = null;
    side = caretSide(event);
  };
  const onPointerDown = (event: PointerEvent) => {
    pressedAt = event.clientY;
  };

  const resized = new ResizeObserver(follow);
  resized.observe(paper);
  const { dom } = view;
  dom.addEventListener("keydown", onKeyDown, true);
  dom.addEventListener("pointerdown", onPointerDown, true);
  const stops = ["focus", "blur", "compositionstart", "compositionend"];
  A.forEach(stops, (name) => dom.addEventListener(name, follow));
  window.addEventListener("focus", follow);
  window.addEventListener("blur", follow);

  editor.on("transaction", restart);
  follow();

  return () => {
    cancelAnimationFrame(frame);
    resized.disconnect();
    dom.removeEventListener("keydown", onKeyDown, true);
    dom.removeEventListener("pointerdown", onPointerDown, true);
    A.forEach(stops, (name) => dom.removeEventListener(name, follow));
    window.removeEventListener("focus", follow);
    window.removeEventListener("blur", follow);
    editor.off("transaction", restart);
  };
}

/**
 * A caret that a person finds at a glance. CSS colors the native caret but
 * cannot size it, so this one is drawn beside the pages, where their scale
 * does not reach it. The scroll box carries it and clips it.
 */
export function PageTextCaret(props: { editor: Editor }) {
  const { editor } = props;
  const ref = useRef<HTMLSpanElement>(null);

  // The place of a caret belongs to the browser and to the editor.
  useEffect(() => {
    if (!ref.current) return;
    return followCaret(editor, ref.current);
  }, [editor]);

  return <span ref={ref} aria-hidden hidden className="page-caret" />;
}
