import type { CoverLetter, RecipientField } from "@lanjut/resume/letter/letter";
import { RECIPIENT_FIELDS } from "@lanjut/resume/letter/letter";
import { A, D, O } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import type { LetterPart, PageTextPlace } from "./page-text";

/** The stored fields of a letter that its page prints, besides its header. */
export type LetterField =
  | "date"
  | "subject"
  | "greeting"
  | "body"
  | "closing"
  | "signature";

/** Where a text of a letter is stored. */
export type LetterAddress =
  | { kind: "letter"; field: LetterField }
  | { kind: "recipient"; field: RecipientField };

const PART_FIELDS: Record<Exclude<LetterPart, "recipient">, LetterField> = {
  letterDate: "date",
  subject: "subject",
  greeting: "greeting",
  closing: "closing",
  signature: "signature",
};

export function letterTextAddress(
  place: PageTextPlace,
): O.Option<LetterAddress> {
  if (place.part === "body") return O.Some({ kind: "letter", field: "body" });
  if (place.part === "recipient") {
    return O.map(
      A.find(RECIPIENT_FIELDS, (field) => field === place.itemId),
      (field) => ({ kind: "recipient", field }) as const,
    );
  }
  return O.map(
    D.get(PART_FIELDS as Partial<Record<string, LetterField>>, place.part),
    (field) => ({ kind: "letter", field: field as LetterField }) as const,
  );
}

/** The stored plain value. None for the body, which is rich text. */
export function readLetterLine(
  letter: CoverLetter,
  address: LetterAddress,
): O.Option<string> {
  if (address.kind === "recipient") {
    return O.Some(letter.recipient[address.field]);
  }
  if (address.field === "body") return O.None;
  return O.Some(letter[address.field]);
}

/** The letter with one text replaced. The same object when it does not fit. */
export function withLetterText(
  letter: CoverLetter,
  address: LetterAddress,
  value: JSONContent | string,
): CoverLetter {
  if (address.kind === "letter" && address.field === "body") {
    return typeof value === "string" ? letter : { ...letter, body: value };
  }
  if (typeof value !== "string") return letter;
  if (address.kind === "recipient") {
    const recipient = { ...letter.recipient, [address.field]: value };
    return { ...letter, recipient };
  }
  if (address.field === "signature") {
    if (value === letter.signature) return letter;
    return { ...letter, signature: value, ownSignature: true };
  }
  return { ...letter, [address.field]: value };
}
