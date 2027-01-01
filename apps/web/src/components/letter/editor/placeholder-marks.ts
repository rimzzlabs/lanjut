/** The placeholders of a letter in an editor. It loads with TipTap only. */
import { placeholderSpans } from "@lanjut/resume/letter/template-body";
import { A, O } from "@mobily/ts-belt";
import { Extension } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import { Plugin, type Selection, TextSelection } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import { textSpans } from "@/lib/page-text-document";

const inDocument = (doc: Node) => textSpans(doc, placeholderSpans);

/** The whole placeholder for a caret in it, so the person can type over it. */
export function placeholderSelection(selection: Selection): Selection {
  const { empty, from: caret, $from } = selection;
  if (!empty) return selection;
  return O.mapWithDefault(
    A.find(inDocument($from.doc), ({ from, to }) => from < caret && caret < to),
    selection,
    ({ from, to }) => TextSelection.create($from.doc, from, to),
  );
}

/** Marks each placeholder that is left. A click in one selects all of it. */
export const PlaceholderMarks = Extension.create({
  name: "placeholderMarks",
  addProseMirrorPlugins() {
    return [
      new Plugin({
        props: {
          decorations: (state) =>
            DecorationSet.create(state.doc, [
              ...A.map(inDocument(state.doc), ({ from, to }) =>
                Decoration.inline(from, to, { class: "letter-placeholder" }),
              ),
            ]),
          handleClick: (view, position, event) => {
            if (event.shiftKey) return false;
            const { doc, tr } = view.state;
            const caret = TextSelection.create(doc, position);
            const whole = placeholderSelection(caret);
            if (whole.empty) return false;
            view.dispatch(tr.setSelection(whole));
            return true;
          },
        },
      }),
    ];
  },
});
