import { isRichEmpty, type RichBlock } from "@lanjut/resume/rich-content";
import { A, S } from "@mobily/ts-belt";
import type { HeaderView } from "../editor/resume-preview";
import type { LetterPreview, RecipientLine } from "./letter-preview";

/** The parts of a letter in reading order. Nothing changes that order. */
export type LetterBlock =
  | { kind: "header"; header: HeaderView }
  | { kind: "date"; text: string }
  | { kind: "recipient"; lines: ReadonlyArray<RecipientLine> }
  | { kind: "subject"; text: string }
  | { kind: "greeting"; text: string }
  | { kind: "body"; body: ReadonlyArray<RichBlock> }
  | { kind: "signOff"; closing: string; signature: string };

export type LetterBlockKind = LetterBlock["kind"];

function isBlank(block: LetterBlock): boolean {
  if (block.kind === "header") return false;
  if (block.kind === "body") return isRichEmpty(block.body);
  if (block.kind === "recipient") {
    return A.every(block.lines, (line) => S.isEmpty(line.text));
  }
  if (block.kind === "signOff") {
    return S.isEmpty(block.closing) && S.isEmpty(block.signature);
  }
  return S.isEmpty(block.text);
}

/** Every part, the empty ones too, for a page that the person types on. */
export function allLetterBlocks(
  letter: LetterPreview,
): ReadonlyArray<LetterBlock> {
  return [
    { kind: "header", header: letter.header },
    { kind: "date", text: letter.date },
    { kind: "recipient", lines: letter.recipient },
    { kind: "subject", text: letter.subject },
    { kind: "greeting", text: letter.greeting },
    { kind: "body", body: letter.body },
    { kind: "signOff", closing: letter.closing, signature: letter.signature },
  ];
}

/** The parts that hold text: what prints and what every export writes. */
export function buildLetterBlocks(
  letter: LetterPreview,
): ReadonlyArray<LetterBlock> {
  return A.reject(allLetterBlocks(letter), isBlank);
}
