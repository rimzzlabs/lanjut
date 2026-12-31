import type { RichTextFeature } from "@lanjut/resume/schema-registry";
import { Toggle } from "@lanjut/ui/components/toggle";
import { A } from "@mobily/ts-belt";
import {
  TextBIcon,
  TextItalicIcon,
  TextUnderlineIcon,
} from "@phosphor-icons/react";
import { type Editor, useEditorState } from "@tiptap/react";
import { BubbleMenu, type BubbleMenuProps } from "@tiptap/react/menus";
import { useTranslations } from "use-intl";
import { hasSelectedText } from "@/lib/page-text-document";
import { RichTextLinkPopover } from "./rich-text-link-popover";

interface RichTextBubbleMenuProps {
  editor: Editor;
  features: readonly RichTextFeature[];
  /** The name that a transaction uses to reach the menu (`setMeta`). */
  pluginKey?: string;
  /** Where the menu goes. Beside the editor by default. */
  appendTo?: BubbleMenuProps["appendTo"];
  options?: BubbleMenuProps["options"];
  linkOpen?: boolean;
  onLinkOpenChange?: (open: boolean) => void;
}

export function RichTextBubbleMenu(props: RichTextBubbleMenuProps) {
  const t = useTranslations("editor.richText");
  const state = useEditorState({
    editor: props.editor,
    selector: (context) => {
      const { editor } = context;
      return {
        bold: editor.isActive("bold"),
        italic: editor.isActive("italic"),
        underline: editor.isActive("underline"),
        link: editor.isActive("link"),
      };
    },
  });

  const has = (feature: RichTextFeature) => A.includes(props.features, feature);

  return (
    <BubbleMenu
      editor={props.editor}
      pluginKey={props.pluginKey}
      appendTo={props.appendTo}
      options={props.options}
      data-rich-text-menu
      onKeyDown={(event) => {
        if (event.key === "Escape") props.editor.commands.focus();
      }}
      // Key off the selection, not editor focus: opening the link popover moves
      // focus to a portaled input outside the menu, which the default
      // focus-based `shouldShow` would treat as a blur and hide the menu.
      // The menu asks this after a delay, when the text can be gone from the
      // page. A menu that shows then stays in the document for good.
      shouldShow={(context) => {
        const { editor, state, view } = context;
        return (
          view.dom.isConnected && editor.isEditable && hasSelectedText(state)
        );
      }}
      className="z-40 flex items-center gap-0.5 rounded-md border border-border bg-popover p-0.5 shadow-md dark:border-input"
    >
      {has("bold") && (
        <Toggle
          size="xs"
          aria-label={t("bold")}
          pressed={state.bold}
          onPressedChange={() =>
            props.editor.chain().focus().toggleBold().run()
          }
        >
          <TextBIcon />
        </Toggle>
      )}
      {has("italic") && (
        <Toggle
          size="xs"
          aria-label={t("italic")}
          pressed={state.italic}
          onPressedChange={() =>
            props.editor.chain().focus().toggleItalic().run()
          }
        >
          <TextItalicIcon />
        </Toggle>
      )}
      {has("underline") && (
        <Toggle
          size="xs"
          aria-label={t("underline")}
          pressed={state.underline}
          onPressedChange={() =>
            props.editor.chain().focus().toggleUnderline().run()
          }
        >
          <TextUnderlineIcon />
        </Toggle>
      )}
      {has("link") && (
        <RichTextLinkPopover
          editor={props.editor}
          active={state.link}
          open={props.linkOpen}
          onOpenChange={props.onLinkOpenChange}
        />
      )}
    </BubbleMenu>
  );
}
