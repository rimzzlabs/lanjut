import { A } from "@mobily/ts-belt";
import { heldText } from "@/lib/page-text-print";
import type { LetterPreview } from "./letter-preview";

const HELD = heldText("");

/** Whether a line prints nothing and only keeps its place on the screen. */
export function isHeldLine(text: string): boolean {
  return text === HELD;
}

/**
 * The letter on a page that the person types on: every empty line keeps its
 * place, so its placeholder has room. Never for a print or an export.
 */
export function withHeldPlaces(letter: LetterPreview): LetterPreview {
  return {
    ...letter,
    header: { ...letter.header, headline: heldText(letter.header.headline) },
    date: heldText(letter.date),
    recipient: A.map(letter.recipient, (line) => ({
      ...line,
      text: heldText(line.text),
    })),
    subject: heldText(letter.subject),
    greeting: heldText(letter.greeting),
    closing: heldText(letter.closing),
    signature: heldText(letter.signature),
  };
}
