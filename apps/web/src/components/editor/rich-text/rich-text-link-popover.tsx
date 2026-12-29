import { Button } from "@lanjut/ui/components/button";
import { Input } from "@lanjut/ui/components/input";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { Toggle } from "@lanjut/ui/components/toggle";
import { S } from "@mobily/ts-belt";
import {
  LinkSimpleHorizontalBreakIcon,
  LinkSimpleHorizontalIcon,
} from "@phosphor-icons/react";
import type { Editor } from "@tiptap/react";
import { useState } from "react";
import { useTranslations } from "use-intl";

interface RichTextLinkPopoverProps {
  editor: Editor;
  active: boolean;
  /** Set both to open the popover from outside, such as with a shortcut. */
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}

/** Accepts bare hosts (prepends https://) and passes through http(s)/mailto. */
function normalizeUrl(input: string): string | null {
  const trimmed = S.trim(input);
  if (S.isEmpty(trimmed)) return null;
  if (/^(https?:\/\/|mailto:)/i.test(trimmed)) return trimmed;
  return `https://${trimmed}`;
}

export function RichTextLinkPopover(props: RichTextLinkPopoverProps) {
  const [localOpen, setLocalOpen] = useState(false);
  const open = props.open ?? localOpen;
  const setOpen = props.onOpenChange ?? setLocalOpen;
  const t = useTranslations("editor.richText");

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        render={
          <Toggle size="xs" pressed={props.active} aria-label={t("link")}>
            <LinkSimpleHorizontalIcon />
          </Toggle>
        }
      />
      <PopoverContent
        align="start"
        className="w-64 gap-2 p-2"
        data-rich-text-menu
        // Focus goes back to the text, not to the button in the menu.
        finalFocus={() => props.editor.view.dom}
      >
        <RichTextLinkForm
          editor={props.editor}
          active={props.active}
          onDone={() => setOpen(false)}
        />
      </PopoverContent>
    </Popover>
  );
}

interface RichTextLinkFormProps {
  editor: Editor;
  active: boolean;
  onDone: () => void;
}

/** Mounts each time the popover opens, so it starts on the link's address. */
function RichTextLinkForm(props: RichTextLinkFormProps) {
  const [url, setUrl] = useState<string>(
    () => props.editor.getAttributes("link").href ?? "",
  );
  const t = useTranslations("editor.richText");

  const apply = () => {
    const href = normalizeUrl(url);
    const chain = props.editor.chain().focus().extendMarkRange("link");
    if (href) chain.setLink({ href }).run();
    else chain.unsetLink().run();
    props.onDone();
  };

  const remove = () => {
    props.editor.chain().focus().extendMarkRange("link").unsetLink().run();
    props.onDone();
  };

  return (
    <>
      <div className="flex items-center gap-2">
        <Input
          autoFocus
          aria-label={t("link")}
          value={url}
          placeholder={t("linkPlaceholder")}
          onChange={(event) => setUrl(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              apply();
            }
          }}
        />
        <Button type="button" size="sm" onClick={apply}>
          {t("apply")}
        </Button>
      </div>
      {props.active && (
        <Button
          type="button"
          size="sm"
          variant="ghost"
          className="justify-start gap-2"
          onClick={remove}
        >
          <LinkSimpleHorizontalBreakIcon /> {t("removeLink")}
        </Button>
      )}
    </>
  );
}
