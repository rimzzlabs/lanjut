import type { SectionType } from "@lanjut/resume/types";
import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { O, S } from "@mobily/ts-belt";
import { LinkSimpleHorizontalIcon } from "@phosphor-icons/react";
import type { Editor } from "@tiptap/react";
import { BubbleMenu, type BubbleMenuProps } from "@tiptap/react/menus";
import { useTranslations } from "use-intl";
import { UrlInput } from "@/components/shared/url-input";
import { type EntryAddress, entryPlace, readPageLine } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import { StoredInput } from "./page-field-inputs";

interface PageLineLinkProps {
  editor: Editor;
  /** Where the link behind the text is stored. */
  address: EntryAddress;
  pluginKey: string;
  options: BubbleMenuProps["options"];
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

const LINK_LABELS = {
  experience: "experience.companyWebsite",
  internship: "internship.companyWebsite",
  projects: "projects.url",
  certifications: "certifications.url",
} as const satisfies Partial<Record<SectionType, string>>;

function useLinkLabel(address: EntryAddress): string {
  const t = useTranslations("editor");
  const type = useResumeStore((state) => {
    if (!state.open) return undefined;
    return O.toUndefined(
      O.map(entryPlace(state.open, address), (found) => found.section.type),
    );
  });
  const key = LINK_LABELS[type as keyof typeof LINK_LABELS];
  return key ? t(key) : t("richText.link");
}

/**
 * The address behind a company, a project, or a certificate, under its name
 * while the person edits that name. Cmd or Ctrl+K opens it too.
 */
export function PageLineLink(props: PageLineLinkProps) {
  const { editor, address } = props;
  const t = useTranslations("editor.pageText");
  const label = useLinkLabel(address);
  const url = useResumeStore((state) => {
    if (!state.open) return "";
    return O.getWithDefault(readPageLine(state.open, address), "");
  });
  const shown = S.isEmpty(S.trim(url)) ? t("addLink") : url;

  return (
    <BubbleMenu
      editor={editor}
      pluginKey={props.pluginKey}
      appendTo={() => document.body}
      options={props.options}
      getReferencedVirtualElement={() => ({
        getBoundingClientRect: () => editor.view.dom.getBoundingClientRect(),
      })}
      data-rich-text-menu
      // See `RichTextBubbleMenu`: a late call must not bring the menu back.
      shouldShow={(context) => context.view.dom.isConnected}
      className="z-40 rounded-md border border-border bg-popover p-0.5 shadow-md dark:border-input"
    >
      <Popover open={props.open} onOpenChange={props.onOpenChange}>
        <PopoverTrigger
          render={
            <Button
              variant="ghost"
              size="xs"
              className="max-w-64"
              aria-label={t("value", { label, value: shown })}
            >
              <LinkSimpleHorizontalIcon />
              <span className="truncate">{shown}</span>
            </Button>
          }
        />
        <PopoverContent
          align="start"
          className="w-80"
          data-rich-text-menu
          // Focus goes back to the text, not to the button under it.
          finalFocus={() => editor.view.dom}
        >
          <form
            onSubmit={(event) => {
              event.preventDefault();
              props.onOpenChange(false);
            }}
          >
            <StoredInput label={label} address={address}>
              {(stored) => (
                <UrlInput
                  id={stored.id}
                  value={stored.value}
                  placeholder="acme.com"
                  onChange={stored.onChange}
                />
              )}
            </StoredInput>
          </form>
        </PopoverContent>
      </Popover>
    </BubbleMenu>
  );
}
