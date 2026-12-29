import { A, S } from "@mobily/ts-belt";
import { heldText } from "@/lib/page-text-print";
import type { LetterPreview, RecipientLine } from "./letter-preview";

const HELD = heldText("");

/** Whether a line prints nothing and only keeps its place on the screen. */
export function isHeldLine(text: string): boolean {
  return text === HELD;
}

/** The width of nothing and the height of a line. */
export const HELD_LINE = HELD;

/** The recipient's lines that print, and the empty ones, in print order. */
export function recipientRows(lines: ReadonlyArray<RecipientLine>): {
  shown: ReadonlyArray<RecipientLine>;
  missing: ReadonlyArray<RecipientLine>;
} {
  const [missing, shown] = A.partition(lines, (line) => S.isEmpty(line.text));
  return { shown, missing };
}

/**
 * The letter on a page that the person types on: every empty line keeps its
 * place, so its placeholder has room. The empty lines of the recipient share
 * one row (`recipientRows`), so they stay empty here. Never for a print or an
 * export.
 */
export function withHeldPlaces(letter: LetterPreview): LetterPreview {
  return {
    ...letter,
    header: { ...letter.header, headline: heldText(letter.header.headline) },
    date: heldText(letter.date),
    subject: heldText(letter.subject),
    greeting: heldText(letter.greeting),
    closing: heldText(letter.closing),
    signature: heldText(letter.signature),
  };
}
