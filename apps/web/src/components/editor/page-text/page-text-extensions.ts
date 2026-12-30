import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { A, D, O, pipe } from "@mobily/ts-belt";
import {
  type AnyExtension,
  Extension,
  type Extensions,
  mergeAttributes,
} from "@tiptap/core";
import Bold from "@tiptap/extension-bold";
import BulletList from "@tiptap/extension-bullet-list";
import Document from "@tiptap/extension-document";
import ListItem from "@tiptap/extension-list-item";
import OrderedList from "@tiptap/extension-ordered-list";
import Text from "@tiptap/extension-text";
import type { Node } from "@tiptap/pm/model";
import { Plugin } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { caretInEmptyText, unprintedSpaces } from "@/lib/page-text-document";
import { singleLine } from "@/lib/page-text-print";
import { buildRichTextExtensions } from "../rich-text/rich-text-extensions";

function hideUnprinted(doc: Node): DecorationSet {
  return DecorationSet.create(doc, [
    ...A.map(unprintedSpaces(doc), (span) =>
      Decoration.inline(span.from, span.to, { class: "page-text-unprinted" }),
    ),
  ]);
}

/**
 * Hides the spaces that the page did not print when the text opened, so no
 * line breaks at another place. A space that the person types now shows.
 */
const UnprintedSpaces = Extension.create({
  name: "unprintedSpaces",
  addProseMirrorPlugins() {
    const plugin: Plugin<DecorationSet> = new Plugin({
      state: {
        init: (_, state) => hideUnprinted(state.doc),
        apply: (transaction, hidden) =>
          hidden.map(transaction.mapping, transaction.doc),
      },
      props: {
        decorations: (state) => plugin.getState(state),
      },
    });
    return [plugin];
  },
});

const CaretInEmptyText = Extension.create({
  name: "caretInEmptyText",
  addProseMirrorPlugins() {
    return [
      new Plugin({
        appendTransaction: (_transactions, _before, state) =>
          caretInEmptyText(state),
      }),
    ];
  },
});

// The same classes as `ResumeRichText`, so a text looks the same in use.
const PAGE_EXTENSIONS: Readonly<Record<string, AnyExtension>> = {
  bold: Bold.configure({ HTMLAttributes: { class: "font-semibold" } }),
  bulletList: BulletList.configure({
    HTMLAttributes: { class: "space-y-1 pl-5 list-disc" },
  }),
  // The page counts every list from 1, so a list that starts at another
  // number shows as it prints.
  orderedList: OrderedList.extend({
    renderHTML(context) {
      const attributes = D.deleteKeys(context.HTMLAttributes, [
        "start",
        "type",
      ]);
      return [
        "ol",
        mergeAttributes(this.options.HTMLAttributes, attributes),
        0,
      ];
    },
  }).configure({ HTMLAttributes: { class: "space-y-1 pl-5 list-decimal" } }),
  // Without the Tab keys of the side panel: Tab goes to the next text, and the
  // page prints no list inside a list.
  listItem: ListItem.extend({
    addKeyboardShortcuts() {
      return { Enter: () => this.editor.commands.splitListItem(this.name) };
    },
  }),
};

/**
 * The formatting of the side panel, drawn as the page prints it. It has no
 * history of its own: undo steps through the résumé, like the floating buttons.
 * `extra` is what one kind of document adds.
 */
export function buildPageTextExtensions(extra: Extensions = []): Extensions {
  return [
    ...extra,
    UnprintedSpaces,
    CaretInEmptyText,
    ...pipe(
      buildRichTextExtensions(PROSE_FEATURES),
      A.reject((extension) => extension.name === "undoRedo"),
      A.map((extension) =>
        O.getWithDefault(D.get(PAGE_EXTENSIONS, extension.name), extension),
      ),
    ),
  ];
}

/** The document is the line itself, so it goes inside a heading or a paragraph. */
const LineDocument = Document.extend({ content: "text*" });

/**
 * Takes a paste or a drop as one line of plain text, and holds the text to the
 * length that the side panel allows.
 */
function plainLine(limit: number) {
  const insert = (view: EditorView, data: DataTransfer | null): boolean => {
    const { from, to } = view.state.selection;
    const room = limit - (view.state.doc.content.size - (to - from));
    const text = singleLine(data?.getData("text/plain") ?? "").slice(0, room);
    view.dispatch(view.state.tr.insertText(text, from, to).scrollIntoView());
    return true;
  };
  return Extension.create({
    name: "plainLine",
    addProseMirrorPlugins() {
      return [
        new Plugin({
          filterTransaction: (transaction, state) => {
            const { size } = transaction.doc.content;
            return size <= limit || size <= state.doc.content.size;
          },
          props: {
            handlePaste: (view, event) => insert(view, event.clipboardData),
            handleDrop: (view, event) => insert(view, event.dataTransfer),
          },
        }),
      ];
    },
  });
}

/** One line with no formatting, for a name, a title, or a company. */
export function buildPageLineExtensions(limit: number): Extensions {
  return [
    LineDocument,
    Text,
    UnprintedSpaces,
    CaretInEmptyText,
    plainLine(limit),
  ];
}
