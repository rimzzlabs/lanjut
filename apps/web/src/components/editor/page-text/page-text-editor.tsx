import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { cn } from "@lanjut/ui/lib/utils";
import { O } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import { type Selection, TextSelection } from "@tiptap/pm/state";
import { type Editor, useEditor } from "@tiptap/react";
import {
  useEffect,
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { SECTION_TITLE_MAX_LENGTH } from "@/lib/forms/section";
import {
  type EntryAddress,
  goesBack,
  isNamePart,
  type PageTextAddress,
  pageLinkAddress,
  readPageLine,
  readPageText,
} from "@/lib/page-text";
import { rangeSelection, showStored } from "@/lib/page-text-document";
import { lineDocument, printedText } from "@/lib/page-text-print";
import { useResumeStore } from "@/lib/store";
import { takeBackPageText, writePageText } from "@/lib/store/page-text-store";
import { markUndoHistory } from "@/lib/store/resume-store";
import { undoKey } from "@/lib/undo-keys";
import { RichTextBubbleMenu } from "../rich-text/rich-text-bubble-menu";
import { PageLineLink } from "./page-line-link";
import { PageTextCaret } from "./page-text-caret";
import type {
  PageTextArrival,
  PageTextSession,
  PageTextView,
} from "./page-text-context";
import {
  buildPageLineExtensions,
  buildPageTextExtensions,
} from "./page-text-extensions";
import { usePageTextLeave } from "./use-page-text-leave";

export interface PageTextEditorProps {
  session: PageTextSession;
  onView: (view: PageTextView) => void;
  onEnd: (session: PageTextSession, reason: "leave" | "escape") => void;
  /** Goes on to the text before or after this one. False when there is none. */
  onStep: (move: PageTextMove) => boolean;
}

export interface PageTextMove {
  from: HTMLElement;
  direction: 1 | -1;
  arrival: PageTextArrival;
  /** Go no further than the element that this selector finds. */
  within?: string;
}

const MENU_KEY = "pageTextMenu";

/** The caret stays clear of the résumé tabs and of the floating bar. */
const CARET_ROOM = { top: 24, right: 0, bottom: 96, left: 0 };

/** The stored text as the page prints it. None when the page lost its place. */
function storedText(session: PageTextSession): O.Option<JSONContent> {
  const { open } = useResumeStore.getState();
  if (!open) return O.None;
  if (session.isLine) {
    return O.map(readPageLine(open, session.address), lineDocument);
  }
  return O.map(readPageText(open, session.address), printedText);
}

function initialEditor(session: PageTextSession) {
  const { isLine } = session;
  return {
    extensions: isLine
      ? buildPageLineExtensions(lineLimit(session.address))
      : buildPageTextExtensions(),
    content: O.getWithDefault(storedText(session), null as JSONContent | null),
    attributes: {
      role: "textbox",
      ...(!isLine && { "aria-multiline": "true" }),
      "aria-label": session.label,
      "data-page-text": session.id,
      ...(session.placeholder && {
        "data-placeholder": session.placeholder,
        "aria-placeholder": session.placeholder,
      }),
      class: cn(
        session.className,
        "page-text cursor-text outline-none",
        isLine && "inline",
      ),
    },
  };
}

/** The first and the last name. */
const NAME_PART =
  '[data-page-text="header/firstName"], [data-page-text="header/lastName"]';

/** Whether an arrow key goes from one half of the name to the other. */
function crossesName(
  session: PageTextSession,
  editor: Editor,
  event: KeyboardEvent,
): boolean {
  const { part } = session.place;
  if (!isNamePart(part)) return false;
  const isPlain = !event.shiftKey && !event.metaKey && !event.ctrlKey;
  const { selection, doc } = editor.state;
  if (!isPlain || event.altKey || !selection.empty) return false;
  if (event.key === "ArrowRight") return selection.head === doc.content.size;
  return event.key === "ArrowLeft" && selection.head === 0;
}

/** The value and the undo steps that a visit to a plain text starts with. */
function openingLine(session: PageTextSession) {
  const { open } = useResumeStore.getState();
  const value = open ? readPageLine(open, session.address) : O.None;
  return { value: O.getWithDefault(value, ""), mark: markUndoHistory() };
}

function storedLink(session: PageTextSession): EntryAddress | null {
  const { open } = useResumeStore.getState();
  if (!open || !session.isLine) return null;
  return O.toNullable(pageLinkAddress(open, session.place));
}

/** The most characters a plain text takes, as in the side panel. */
function lineLimit(address: PageTextAddress): number {
  if (address.kind === "sectionTitle") return SECTION_TITLE_MAX_LENGTH;
  return Number.POSITIVE_INFINITY;
}

/** Selects the link or the word at the caret, for a shortcut that needs a text. */
function selectLinkTarget(editor: Editor): boolean {
  if (!editor.state.selection.empty) return true;
  if (editor.isActive("link")) {
    return editor.chain().extendMarkRange("link").run();
  }
  const { $from } = editor.state.selection;
  const text = $from.parent.textBetween(0, $from.parent.content.size);
  const before = /\S*$/.exec(text.slice(0, $from.parentOffset))?.[0] ?? "";
  const after = /^\S*/.exec(text.slice($from.parentOffset))?.[0] ?? "";
  if (!before && !after) return false;
  return editor.commands.setTextSelection({
    from: $from.pos - before.length,
    to: $from.pos + after.length,
  });
}

/**
 * The editor of the text in use. `PageTextHost` puts its element on the page.
 * Only the caret is drawn here, beside the pages, and the menu is on `body`,
 * where the page's scale and clip do not reach it.
 */
export function PageTextEditor(props: PageTextEditorProps) {
  const { session } = props;
  const [initial] = useState(() => initialEditor(session));
  const [opening] = useState(() => openingLine(session));
  const [linkOpen, setLinkOpen] = useState(false);
  // The menu needs its place before the link popover can stand on it.
  const linkWaits = useRef(false);

  const leave = useEffectEvent(() => props.onEnd(session, "leave"));

  // The link behind a plain text, such as the website of a company.
  const [lineLink] = useState(() => storedLink(session));

  const save = (value: JSONContent | string): boolean => {
    const { address } = session;
    const { value: opened, mark } = opening;
    if (
      typeof value === "string" &&
      goesBack({ address, opened, typed: value })
    ) {
      return takeBackPageText({ address, value: opened }, mark);
    }
    return writePageText({ address, value });
  };

  const openLink = (editor: Editor) => {
    if (session.isLine && !lineLink) return;
    if (!session.isLine && !selectLinkTarget(editor)) return;
    linkWaits.current = true;
    const { view } = editor;
    // The menu hides while its text is out of view.
    view.dispatch(view.state.tr.setMeta(MENU_KEY, "show").scrollIntoView());
    view.dispatch(view.state.tr.setMeta(MENU_KEY, "updatePosition"));
  };

  const onKeyDown = (event: KeyboardEvent): boolean => {
    linkWaits.current = false;
    const isEnter = event.key === "Enter" && !event.isComposing;
    if (event.key === "Escape" || (session.isLine && isEnter)) {
      props.onEnd(session, "escape");
      return true;
    }
    if (event.key === "Tab" && editor) {
      const direction = event.shiftKey ? -1 : 1;
      const from = editor.view.dom;
      return props.onStep({
        from,
        direction,
        arrival: { caret: "start", byPointer: false },
      });
    }
    if (editor && crossesName(session, editor, event)) {
      const forward = event.key === "ArrowRight";
      return props.onStep({
        from: editor.view.dom,
        direction: forward ? 1 : -1,
        // The caret goes on in one name, so a mouse start stays one.
        arrival: {
          caret: forward ? "start" : "end",
          byPointer: session.byPointer,
        },
        within: NAME_PART,
      });
    }
    const step = undoKey(event);
    if (step === "undo" && editor && isTakenBack(editor)) {
      showStoredText(editor);
      return true;
    }
    if (step) {
      useResumeStore.getState()[step]();
      return true;
    }
    const isLinkKey = (event.metaKey || event.ctrlKey) && event.key === "k";
    if (isLinkKey && editor) {
      openLink(editor);
      return true;
    }
    return false;
  };
  const onKeyDownRef = useRef(onKeyDown);
  onKeyDownRef.current = onKeyDown;

  const [editorProps] = useState(() => ({
    attributes: initial.attributes,
    scrollMargin: CARET_ROOM,
    scrollThreshold: CARET_ROOM,
    handleKeyDown: (_: unknown, event: KeyboardEvent) =>
      onKeyDownRef.current(event),
    handleDOMEvents: { beforeinput: undoFromMenu },
  }));

  const editor = useEditor({
    immediatelyRender: true,
    shouldRerenderOnTransaction: false,
    extensions: initial.extensions,
    content: initial.content,
    editorProps,
    onUpdate: (context) => {
      const value = session.isLine
        ? context.editor.state.doc.textContent
        : context.editor.getJSON();
      if (!save(value)) {
        props.onEnd(session, "leave");
      }
    },
  });

  // An emptied first name is in the store already: only the editor lacks it.
  const isTakenBack = (current: Editor): boolean =>
    session.isLine &&
    goesBack({
      address: session.address,
      opened: opening.value,
      typed: current.state.doc.textContent,
    });

  const showStoredText = (current: Editor) => {
    O.tap(storedText(session), (value) =>
      O.tap(showStored({ state: current.state, value }), (change) =>
        current.view.dispatch(change.scrollIntoView()),
      ),
    );
  };

  usePageTextLeave(editor, leave);

  const announce = useEffectEvent((view: PageTextView) => props.onView(view));

  // The editor's element, its selection, and its focus belong to the browser.
  // A layout effect puts them on the page before the next paint.
  useLayoutEffect(() => {
    const { view } = editor;
    const { doc } = view.state;
    const selection = openingSelection(doc, session.range);
    view.dispatch(view.state.tr.setSelection(selection));
    let moves = 0;
    announce({
      sessionId: session.sessionId,
      dom: view.dom,
      placed: () => {
        // The link popover holds the focus. The text gets it back from there.
        if (moves > 0 && linkPopoverHasFocus()) return;
        view.focus();
        if (moves > 0) view.dispatch(view.state.tr.scrollIntoView());
        moves += 1;
      },
    });
  }, [editor, session]);

  // An undo, a redo, or a reload replaces the document in the store.
  useEffect(
    () =>
      useResumeStore.subscribe((state, before) => {
        if (state.undoEpoch === before.undoEpoch) return;
        const stored = storedText(session);
        if (O.isNone(stored)) {
          leave();
          return;
        }
        O.tap(showStored({ state: editor.state, value: stored }), (change) =>
          editor.view.dispatch(change.scrollIntoView()),
        );
      }),
    [editor, session],
  );

  const [menuOptions] = useState(() => ({
    strategy: "fixed" as const,
    ...(session.isLine && { placement: "bottom-start" as const }),
    hide: true,
    scrollTarget: session.viewport ?? undefined,
    onUpdate: () => {
      if (!linkWaits.current) return;
      linkWaits.current = false;
      setLinkOpen(true);
    },
  }));

  return (
    <>
      <PageTextCaret editor={editor} />
      {lineLink && (
        <PageLineLink
          editor={editor}
          address={lineLink}
          pluginKey={MENU_KEY}
          options={menuOptions}
          open={linkOpen}
          onOpenChange={setLinkOpen}
        />
      )}
      {!session.isLine && (
        <RichTextBubbleMenu
          editor={editor}
          features={PROSE_FEATURES}
          pluginKey={MENU_KEY}
          appendTo={bodyElement}
          options={menuOptions}
          linkOpen={linkOpen}
          onLinkOpenChange={setLinkOpen}
        />
      )}
    </>
  );
}

function openingSelection(
  doc: Node,
  range: PageTextSession["range"],
): Selection {
  if (range === "end") return TextSelection.atEnd(doc);
  if (range) return rangeSelection(doc, range);
  return TextSelection.atStart(doc);
}

function bodyElement(): HTMLElement {
  return document.body;
}

function linkPopoverHasFocus(): boolean {
  return Boolean(document.activeElement?.closest("[data-rich-text-menu]"));
}

/** The browser's Edit menu asks for an undo with no key press. */
function undoFromMenu(_: unknown, event: InputEvent): boolean {
  const isUndo = event.inputType === "historyUndo";
  if (!isUndo && event.inputType !== "historyRedo") return false;
  event.preventDefault();
  const store = useResumeStore.getState();
  if (isUndo) store.undo();
  else store.redo();
  return true;
}
