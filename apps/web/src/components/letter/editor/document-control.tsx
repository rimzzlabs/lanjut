import { Separator } from "@lanjut/ui/components/separator";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import {
  CaretDownIcon,
  EnvelopeSimpleIcon,
  FileTextIcon,
} from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { STRIP_SHADE } from "@/components/editor/resume-tabs/strip-button";

/** The résumé has the icon of its tab. */
export const DOCUMENT_ICONS = {
  resume: FileTextIcon,
  letter: EnvelopeSimpleIcon,
} as const;

export interface DocumentName {
  kind: keyof typeof DOCUMENT_ICONS;
  name: string;
}

/**
 * The button at the end of the strip, on the center line of the tabs. Its text
 * is as dark as the title of the active tab. For a finger it is 44px tall: it
 * takes the whole strip and 4px of the desk under it.
 */
export const DOCUMENT_BUTTON = cn(
  STRIP_SHADE,
  "relative z-10 mb-1 h-7 min-w-0 shrink gap-1.5 rounded-[min(var(--radius-md),8px)] border-0 px-2 text-sm font-medium text-foreground pointer-coarse:after:absolute pointer-coarse:after:inset-x-0 pointer-coarse:after:-top-2 pointer-coarse:after:-bottom-2",
);

/** What the button shows: the icon, the name, and a caret when it opens a menu. */
export function DocumentLabel(props: DocumentName & { caret?: boolean }) {
  const Icon = DOCUMENT_ICONS[props.kind];

  return (
    <>
      <Icon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
      <span className="truncate">{props.name}</span>
      {props.caret && (
        <CaretDownIcon
          aria-hidden
          className="size-3 shrink-0 text-muted-foreground"
        />
      )}
    </>
  );
}

interface DocumentControlProps {
  /** Every name that the button can show, to keep the room of the longest. */
  names?: ReadonlyArray<DocumentName>;
  children: ReactNode;
}

/**
 * The place of the button, apart from the tabs. A rule stands before it. The
 * tabs beside it keep their width on each document, because the place is as
 * wide as the longest name. The button keeps to the end of it.
 */
export function DocumentControl(props: DocumentControlProps) {
  const { names = [] } = props;

  return (
    <div className="ml-2 grid max-w-32 shrink-0 grid-cols-[minmax(0,auto)] items-end sm:max-w-54">
      {A.uniqBy(names, (item) => `${item.kind} ${item.name}`).map((item) => (
        <span
          key={`${item.kind} ${item.name}`}
          aria-hidden
          className="invisible col-start-1 row-start-1 ml-2.25 flex h-0 min-w-0 gap-1.5 overflow-hidden px-2 text-sm font-medium"
        >
          <DocumentLabel {...item} caret />
        </span>
      ))}
      <div className="col-start-1 row-start-1 flex max-w-full min-w-0 items-end gap-2 justify-self-end">
        {/* The border token is the color of the strip in the light theme. */}
        <Separator
          orientation="vertical"
          className="mb-2.5 bg-foreground/12 data-vertical:h-4 data-vertical:self-end"
        />
        {props.children}
      </div>
    </div>
  );
}
