import { A, S } from "@mobily/ts-belt";
import { type Document, Paragraph, TextRun } from "docx";
import type { NumberedLists } from "../editor/docx/docx-numbering";
import {
  headerParagraphs,
  richParagraphs,
  wordDocument,
} from "../editor/docx/resume-to-docx";
import { buildLetterBlocks, type LetterBlock } from "./letter-blocks";
import type { LetterPreview } from "./letter-preview";

/** Space after a paragraph of a letter, in twips. */
const PARAGRAPH_GAP = 200;

/** 11 pt, as on the page, in half points. The header keeps its own sizes. */
const TEXT_SIZE = 22;

/** Word opens Calibri wider than the page does, so 1.25 lines look the same. */
const LINE = 300;

/** Lines that belong together, with the gap after the last one. */
function lineParagraphs(
  texts: ReadonlyArray<string>,
  bold = false,
): ReadonlyArray<Paragraph> {
  const present = A.reject(texts, S.isEmpty);
  return A.mapWithIndex(present, (index, text) => {
    const isLast = index === A.length(present) - 1;
    return new Paragraph({
      spacing: { after: isLast ? PARAGRAPH_GAP : 0, line: LINE },
      children: [new TextRun({ text, bold, size: TEXT_SIZE })],
    });
  });
}

function blockParagraphs(
  block: LetterBlock,
  numbers: NumberedLists,
): ReadonlyArray<Paragraph> {
  if (block.kind === "header") return headerParagraphs(block.header);
  if (block.kind === "recipient") {
    return lineParagraphs(A.map(block.lines, (line) => line.text));
  }
  if (block.kind === "body") {
    return richParagraphs(block.body, {
      after: PARAGRAPH_GAP,
      size: TEXT_SIZE,
      line: LINE,
      numbers,
    });
  }
  if (block.kind === "signOff") {
    return A.flatMap([block.closing, block.signature], (text) =>
      lineParagraphs([text]),
    );
  }
  return lineParagraphs([block.text], block.kind === "subject");
}

/** The letter as a Word document, in reading order, with no table or column. */
export function buildLetterDocx(letter: LetterPreview): Document {
  const blocks = buildLetterBlocks(letter);
  const body = A.flatMap(blocks, (block) =>
    block.kind === "body" ? block.body : [],
  );
  return wordDocument(body, (numbers) =>
    A.flatMap(blocks, (block) => blockParagraphs(block, numbers)),
  );
}
