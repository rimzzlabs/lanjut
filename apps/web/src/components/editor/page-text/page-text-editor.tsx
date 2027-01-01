import { splitRetypedName } from "@lanjut/resume/person-name";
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
import {
  PlaceholderMarks,
  placeholderSelection,
} from "@/components/letter/editor/placeholder-marks";
import { useOpenDocument } from "@/hooks/use-open-document";
import { SECTION_TITLE_MAX_LENGTH } from "@/lib/forms/section";
import {
  type EntryAddress,
  goesBack,
  isFamilyNameFirst,
  type PageTextAddress,
  pageLinkAddress,
  readName,
  readPageLine,
  readPageText,
} from "@/lib/page-text";
import {
  moveListLevel,
  rangeSelection,
  showStored,
} from "@/lib/page-text-document";
import {
  isPrintedEmpty,
  lineDocument,
  printedText,
} from "@/lib/page-text-print";
import type { OpenDocument } from "@/lib/store/open-document";
import { undoKey } from "@/lib/undo-keys";
import { RichTextBubbleMenu } from "../rich-text/rich-text-bubble-menu";
import { PageLineLink } from "./page-line-link";
import { PageTextCaret } from "./page-text-caret";
import type {
  PageTextMove,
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

const MENU_KEY = "pageTextMenu";

/** The caret stays clear of the résumé tabs and of the floating bar. */
const CARET_ROOM = { top: 24, right: 0, bottom: 96, left: 0 };

/** The stored text as the page prints it. None when the page lost its place. */
function storedText(
  document: OpenDocument,
  session: PageTextSession,
): O.Option<JSONContent> {
  const { open } = document.store.getState();
  if (!open) return O.None;
  if (session.isLine) {
    return O.map(readPageLine(open, session.address), lineDocument);
  }
  return O.map(readPageText(open, session.address), printedText);
}

function isLetterBody(session: PageTextSession): boolean {
  return session.address.kind === "letter" && !session.isLine;
}

function initialEditor(document: OpenDocument, session: PageTextSession) {
  const { isLine } = session;
  return {
    extensions: isLine
      ? buildPageLineExtensions(lineLimit(session.address))
      : buildPageTextExtensions(
          isLetterBody(session) ? [PlaceholderMarks] : [],
        ),
    content: O.getWithDefault(
      storedText(document, session),
      null as JSONContent | null,
    ),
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

/** What a visit to a text starts with, for a name that goes back to it. */
function openingName(document: OpenDocument, session: PageTextSession) {
  const { open } = document.store.getState();
  if (!open || session.address.kind !== "name") return null;
  return {
    name: readName(open),
    familyNameFirst: isFamilyNameFirst(open),
    isEmpty: isPrintedEmpty(open, session.address),
    takeBack: document.startVisit(),
  };
}

function storedLink(
  document: OpenDocument,
  session: PageTextSession,
): EntryAddress | null {
  const { open } = document.store.getState();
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
  const document = useOpenDocument();
  const [initial] = useState(() => initialEditor(document, session));
  const [opening] = useState(() => openingName(document, session));
  const [linkOpen, setLinkOpen] = useState(false);
  // The menu needs its place before the link popover can stand on it.
  const linkWaits = useRef(false);

  const leave = useEffectEvent(() => props.onEnd(session, "leave"));

  // The link behind a plain text, such as the website of a company.
  const [lineLink] = useState(() => storedLink(document, session));

  const save = (value: JSONContent | string): boolean => {
    const { address } = session;
    if (!opening || typeof value !== "string") {
      return document.writeText({ address, value });
    }
    const { name: before, familyNameFirst, takeBack } = opening;
    if (goesBack(address, value)) {
      return takeBack({ address, value: before });
    }
    const name = splitRetypedName({ text: value, before, familyNameFirst });
    return document.writeText({ address, value: name });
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
      const moved = moveListLevel(editor.state, direction);
      if (O.isSome(moved)) {
        editor.view.dispatch(moved.scrollIntoView());
        return true;
      }
      const from = editor.view.dom;
      return props.onStep({ from, direction });
    }
    const step = undoKey(event);
    if (step === "undo" && editor && isTakenBack(editor)) {
      showStoredText(editor);
      return true;
    }
    if (step) {
      document.store.getState()[step]();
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
    handleDOMEvents: {
      beforeinput: (_: unknown, event: InputEvent) =>
        undoFromMenu(document, event),
    },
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

  // The store has the name that an emptied text goes back to.
  const isTakenBack = (current: Editor): boolean =>
    opening !== null &&
    !opening.isEmpty &&
    goesBack(session.address, current.state.doc.textContent);

  const showStoredText = (current: Editor) => {
    O.tap(storedText(document, session), (value) =>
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
    const opening = openingSelection(doc, session.range);
    const selection =
      isLetterBody(session) && isPlace(session.range)
        ? placeholderSelection(opening)
        : opening;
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
      document.store.subscribe((state, before) => {
        if (state.undoEpoch === before.undoEpoch) return;
        const stored = storedText(document, session);
        if (O.isNone(stored)) {
          leave();
          return;
        }
        O.tap(showStored({ state: editor.state, value: stored }), (change) =>
          editor.view.dispatch(change.scrollIntoView()),
        );
      }),
    [editor, session, document],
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

/** A place that the pointer gave, and not one that a key gave. */
function isPlace(range: PageTextSession["range"]): boolean {
  return range !== null && range !== "end";
}

function bodyElement(): HTMLElement {
  return window.document.body;
}

function linkPopoverHasFocus(): boolean {
  return Boolean(
    window.document.activeElement?.closest("[data-rich-text-menu]"),
  );
}

/** The browser's Edit menu asks for an undo with no key press. */
function undoFromMenu(document: OpenDocument, event: InputEvent): boolean {
  const isUndo = event.inputType === "historyUndo";
  if (!isUndo && event.inputType !== "historyRedo") return false;
  event.preventDefault();
  const store = document.store.getState();
  if (isUndo) store.undo();
  else store.redo();
  return true;
}
