import type { RichBlock } from "@lanjut/resume/rich-content";
import { richBlocksToText } from "@lanjut/resume/rich-rows";
import { A, pipe, S } from "@mobily/ts-belt";
import { buildLetterBlocks, type LetterBlock } from "./letter-blocks";
import type { LetterPreview } from "./letter-preview";

function lines(texts: ReadonlyArray<string>): string {
  return A.join(A.reject(texts, S.isEmpty), "\n");
}

/** A blank line parts two paragraphs. The items of a list stay together. */
function bodyText(body: ReadonlyArray<RichBlock>): string {
  return pipe(
    body,
    A.map((block) => lines(richBlocksToText([block]))),
    A.reject(S.isEmpty),
    A.join("\n\n"),
  );
}

function blockText(block: LetterBlock): string {
  if (block.kind === "header") {
    const { fullName, headline, contacts } = block.header;
    return lines([
      fullName,
      headline,
      ...A.map(contacts, (contact) => contact.address),
    ]);
  }
  if (block.kind === "recipient") {
    return lines(A.map(block.lines, (line) => line.text));
  }
  if (block.kind === "body") return bodyText(block.body);
  if (block.kind === "signOff") return lines([block.closing, block.signature]);
  return block.text;
}

/** The letter as plain text in reading order, ready to paste into a form. */
export function letterToText(letter: LetterPreview): string {
  return `${pipe(
    buildLetterBlocks(letter),
    A.map(blockText),
    A.reject(S.isEmpty),
    A.join("\n\n"),
  )}\n`;
}
