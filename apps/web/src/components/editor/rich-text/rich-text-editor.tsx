import { emptyRichTextValue } from "@lanjut/resume";
import type { RichTextFeature } from "@lanjut/resume/schema-registry";
import { O } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { EditorContent, useEditor } from "@tiptap/react";
import { useEffect, useRef } from "react";
import { PlaceholderMarks } from "@/components/letter/editor/placeholder-marks";
import { useLeaveKey } from "@/hooks/use-leave-key";
import { showStored } from "@/lib/page-text-document";
import { RichTextBubbleMenu } from "./rich-text-bubble-menu";
import { buildRichTextExtensions } from "./rich-text-extensions";
import { RichTextToolbar } from "./rich-text-toolbar";

interface RichTextEditorProps {
  value: JSONContent | undefined;
  features: readonly RichTextFeature[];
  onChange: (value: JSONContent) => void;
  onBlur?: () => void;
  placeholder?: string;
  /** Marks the placeholders of the template of a cover letter. */
  marksPlaceholders?: boolean;
  id?: string;
}

function idAttribute(id: string | undefined): Record<string, string> {
  if (!id) return {};
  return { id };
}

/**
 * Restricted rich-text control. `value` seeds the document, then edits flow out
 * through `onChange`. While the person types here, `value` never flows back,
 * because that would move the caret. A `value` that changes at another time is
 * an edit of the same text on the résumé page, and the document follows it.
 */
export function RichTextEditor(props: RichTextEditorProps) {
  // The editor is created once; keep the change handlers current through refs so
  // a re-render with new callbacks (e.g. an experience entry shifting index) is
  // always reflected, without recreating the editor.
  const onChangeRef = useRef(props.onChange);
  onChangeRef.current = props.onChange;
  const onBlurRef = useRef(props.onBlur);
  onBlurRef.current = props.onBlur;
  const leavesField = useLeaveKey();

  const editor = useEditor({
    immediatelyRender: false,
    extensions: [
      ...buildRichTextExtensions(props.features, props.placeholder),
      ...(props.marksPlaceholders ? [PlaceholderMarks] : []),
    ],
    content: props.value ?? emptyRichTextValue(),
    editorProps: {
      attributes: {
        ...idAttribute(props.id),
        class:
          "tiptap-content max-h-56 min-h-24 overflow-y-auto rounded-md border border-input bg-transparent px-3 py-2 text-sm text-foreground outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/30 group-data-[invalid=true]/field:border-destructive group-data-[invalid=true]/field:ring-3 group-data-[invalid=true]/field:ring-destructive/20",
      },
      // True keeps the key from the list, and the browser still moves the
      // focus. `handleKeyDown` cannot do that: its true stops the browser too.
      handleDOMEvents: {
        keydown: (_, event) => leavesField(event),
      },
    },
    onUpdate: (context) => {
      const { editor } = context;
      return onChangeRef.current(editor.getJSON());
    },
    onBlur: () => onBlurRef.current?.(),
  });

  const { value } = props;
  useEffect(() => {
    if (!editor || editor.isFocused || !value) return;
    O.tap(showStored({ state: editor.state, value }), editor.view.dispatch);
  }, [editor, value]);

  if (!editor) return null;

  return (
    <div className="flex flex-col gap-1.5">
      <RichTextToolbar editor={editor} features={props.features} />
      <RichTextBubbleMenu editor={editor} features={props.features} />
      <EditorContent editor={editor} />
    </div>
  );
}
