import { Extension } from "@tiptap/core";
import { Plugin } from "@tiptap/pm/state";
import { wordListsToHtml } from "@/lib/word-lists";

/**
 * Keeps the lists of Word in a paste. A field with no lists in its schema gets
 * each item as a paragraph. A paste without format never comes here.
 */
export const WordPaste = Extension.create({
  name: "wordPaste",
  addProseMirrorPlugins() {
    return [new Plugin({ props: { transformPastedHTML: wordListsToHtml } })];
  },
});
