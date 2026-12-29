import type { Resume } from "@lanjut/resume";
import { createContext } from "react";
import type { PageTextAddress } from "@/lib/page-text";
import type { TextRange } from "@/lib/page-text-document";

/** What the person opened, and where the caret goes. */
export interface PageTextRequest {
  blockId: string;
  address: PageTextAddress;
  label: string;
  /** The classes of the printed text, so the editor looks the same. */
  className: string;
  /** Null puts the caret at the start of the text. */
  range: TextRange | null;
  /** The box that scrolls the pages. */
  viewport: HTMLElement | null;
}

/** The one text in use. */
export interface PageTextSession extends PageTextRequest {
  id: number;
}

/** The editor of the text in use, once it exists. */
export interface PageTextView {
  sessionId: number;
  dom: HTMLElement;
  /** Called each time the editor gets a place on a page. */
  placed: () => void;
}

export interface PageTextPage {
  resume: Resume;
  /** Null until the editor of the text in use can take its place. */
  open: { blockId: string; view: PageTextView } | null;
  /** The text that Escape left. It holds the focus and shows a ring. */
  restingId: string | null;
  start: (request: PageTextRequest) => void;
  endRest: () => void;
}

/** Null where the page cannot be edited. */
export const PageTextPageContext = createContext<PageTextPage | null>(null);

/** The block of the page that a text is part of. */
export const PageTextBlockContext = createContext("");
