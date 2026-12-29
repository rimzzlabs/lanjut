import { A, pipe, S } from "@mobily/ts-belt";
import { type Document, Paragraph, TextRun } from "docx";
import {
  headerParagraphs,
  richParagraphs,
  wordDocument,
} from "../editor/docx/resume-to-docx";
import { buildLetterBlocks, type LetterBlock } from "./letter-blocks";
import type { LetterPreview } from "./letter-preview";

/** Space after a paragraph of a letter, in twips. */
const PARAGRAPH_GAP = 200;

/** Lines that belong together, with the gap after the last one. */
function lineParagraphs(
  texts: ReadonlyArray<string>,
  bold = false,
): ReadonlyArray<Paragraph> {
  const present = A.reject(texts, S.isEmpty);
  return A.mapWithIndex(present, (index, text) => {
    const isLast = index === A.length(present) - 1;
    return new Paragraph({
      spacing: { after: isLast ? PARAGRAPH_GAP : 0 },
      children: [new TextRun({ text, bold })],
    });
  });
}

function blockParagraphs(block: LetterBlock): ReadonlyArray<Paragraph> {
  if (block.kind === "header") return headerParagraphs(block.header);
  if (block.kind === "recipient") {
    return lineParagraphs(A.map(block.lines, (line) => line.text));
  }
  if (block.kind === "body") return richParagraphs(block.body, PARAGRAPH_GAP);
  if (block.kind === "signOff") {
    return A.flatMap([block.closing, block.signature], (text) =>
      lineParagraphs([text]),
    );
  }
  return lineParagraphs([block.text], block.kind === "subject");
}

/** The letter as a Word document, in reading order, with no table or column. */
export function buildLetterDocx(letter: LetterPreview): Document {
  return pipe(
    buildLetterBlocks(letter),
    A.flatMap(blockParagraphs),
    wordDocument,
  );
}
