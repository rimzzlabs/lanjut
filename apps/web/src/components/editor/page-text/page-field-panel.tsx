import { isLinkUnusable } from "@lanjut/resume/header-links";
import {
  Popover,
  PopoverContent,
  PopoverTitle,
} from "@lanjut/ui/components/popover";
import { O } from "@mobily/ts-belt";
import { useRef, useState } from "react";
import { type PageTextAddress, readPageLink } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import { PageFieldInputs } from "./page-field-inputs";
import type { PageTextTarget } from "./page-text-context";

export interface PageFieldPanelProps {
  target: PageTextTarget;
  /** The printed value now. Null while the page does not show it. */
  find: () => HTMLElement | null;
  onEnd: () => void;
}

/** Follows the printed value, and stays at its last place when it is gone. */
function buildAnchor(find: () => HTMLElement | null) {
  const last = { rect: new DOMRect() };
  return {
    getBoundingClientRect: () => {
      const element = find();
      if (element) last.rect = element.getBoundingClientRect();
      return last.rect;
    },
  };
}

/** The first input that a person types in. A select brings a hidden one. */
function firstInput(form: HTMLElement | null): HTMLElement | true {
  return form?.querySelector<HTMLElement>("input:not([aria-hidden])") ?? true;
}

function holdsUnusableLink(address: PageTextAddress): boolean {
  const { open } = useResumeStore.getState();
  if (!open || address.kind !== "link") return false;
  return O.mapWithDefault(
    readPageLink(open, address.linkId),
    false,
    isLinkUnusable,
  );
}

function blurActive(): void {
  if (document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
}

/**
 * The stored fields behind one printed value, in a popover at that value. Each
 * change goes to the résumé at once, as in the side panel.
 */
export function PageFieldPanel(props: PageFieldPanelProps) {
  const { target } = props;
  const [open, setOpen] = useState(true);
  const formRef = useRef<HTMLFormElement>(null);
  const [anchor] = useState(() => buildAnchor(props.find));

  return (
    <Popover
      open={open}
      onOpenChange={setOpen}
      onOpenChangeComplete={(isOpen) => {
        if (!isOpen) props.onEnd();
      }}
    >
      <PopoverContent
        anchor={anchor}
        align="start"
        className="w-80"
        initialFocus={() => firstInput(formRef.current)}
        finalFocus={() => props.find() ?? true}
      >
        <PopoverTitle>{target.label}</PopoverTitle>
        <form
          ref={formRef}
          className="flex flex-col gap-3"
          onSubmit={(event) => {
            event.preventDefault();
            // The error shows once the input loses the focus.
            if (holdsUnusableLink(target.address)) blurActive();
            else setOpen(false);
          }}
        >
          <PageFieldInputs target={target} />
          {/* Enter in a form with several inputs needs a submit button. */}
          <button type="submit" hidden />
        </form>
      </PopoverContent>
    </Popover>
  );
}
