import type { Resume } from "@lanjut/resume";
import { createContext, type RefObject } from "react";
import type { PageTextAddress, PageTextPlace } from "@/lib/page-text";
import type { TextRange } from "@/lib/page-text-document";

/** The words that tell a screen reader user which keys move and open. */
export const PAGE_TEXT_HINT_ID = "page-text-hint";

/** A text of the page that the person opened. */
export interface PageTextTarget {
  /** See `pageTextId`. */
  id: string;
  place: PageTextPlace;
  address: PageTextAddress;
  label: string;
  /** Shows in the open text while it is empty. Only where nothing follows it. */
  placeholder?: string;
}

export interface PageTextRequest extends PageTextTarget {
  /** A plain text: one line, no formatting. */
  isLine: boolean;
  /** The classes of the printed text, so the editor looks the same. */
  className: string;
  /** Null puts the caret at the start of the text. */
  range: TextRange | "end" | null;
  /** The mouse or a finger opened it, so no ring shows when it closes. */
  byPointer: boolean;
  /** The box that scrolls the pages. */
  viewport: HTMLElement | null;
}

/** The one text in use. */
export interface PageTextSession extends PageTextRequest {
  sessionId: number;
}

/** The editor of the text in use, once it exists. */
export interface PageTextView {
  sessionId: number;
  dom: HTMLElement;
  /** Called each time the editor gets a place on a page. */
  placed: () => void;
}

/** How a key brings the person into the next text. */
export interface PageTextArrival {
  caret: "start" | "end";
  byPointer: boolean;
}

export interface PageTextMove {
  from: HTMLElement;
  direction: 1 | -1;
  arrival: PageTextArrival;
  /** Go no further than the element that this selector finds. */
  within?: string;
}

export interface PageTextPage {
  resume: Resume;
  /** Null until the editor of the text in use can take its place. */
  open: { id: string; view: PageTextView } | null;
  /** The text whose popover or menu is open. */
  fieldId: string | null;
  /** The text that Escape or Enter left. It takes the focus back. */
  restingId: string | null;
  /** The text that takes the focus back with no ring, after a mouse opened it. */
  quietId: string | null;
  /** Set while a key moves on from a text in use: the next one opens there. */
  opensOnFocus: RefObject<PageTextArrival | null>;
  /** Goes on to the next text, also from a date that Tab came to. */
  step: (move: PageTextMove) => boolean;
  /** The date or contact that Tab came to from an open text. */
  tabbedId: RefObject<string | null>;
  start: (request: PageTextRequest) => void;
  openField: (target: PageTextTarget, byPointer: boolean) => void;
  endRest: () => void;
}

/** Null where the page cannot be edited. */
export const PageTextPageContext = createContext<PageTextPage | null>(null);

/** The one text of a block that Tab stops at. */
export const PageTextStopContext = createContext<string | null>(null);

/** The block of the page that a text is part of. */
export const PageTextBlockContext = createContext("");
