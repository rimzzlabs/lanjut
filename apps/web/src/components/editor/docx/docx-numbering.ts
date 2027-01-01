import type { RichBlock, RichList } from "@lanjut/resume/rich-content";
import { type RichRow, richRows } from "@lanjut/resume/rich-rows";
import { A } from "@mobily/ts-belt";
import {
  AlignmentType,
  type INumberingOptions,
  type IParagraphOptions,
  LevelFormat,
} from "docx";

type NumberingConfig = INumberingOptions["config"][number];

/** The Word numbering of each numbered list. Each one counts on its own. */
export type NumberedLists = ReadonlyMap<RichList, string>;

/** Word has nine levels in a list. */
const WORD_LEVELS = 9;

/** From this level on, a sub-point has no more indent, as on the page. */
const DEEPEST_INDENT = 3;

/** The indent of a first level in Word's own bullet list, in twips. */
const FIRST_INDENT = 720;
const INDENT_STEP = 360;

const SUB_DOTS = "sub-dots";

function textIndent(level: number): number {
  return FIRST_INDENT + (Math.min(level, DEEPEST_INDENT) - 1) * INDENT_STEP;
}

function wordLevels(
  sign: (level: number) => { format: "bullet" | "decimal"; text: string },
  start: number,
): NumberingConfig["levels"] {
  return A.makeWithIndex(WORD_LEVELS, (index) => ({
    level: index,
    start,
    alignment: AlignmentType.LEFT,
    ...sign(index + 1),
    style: {
      paragraph: {
        indent: { left: textIndent(index + 1), hanging: INDENT_STEP },
      },
    },
  }));
}

function numberedIn(blocks: ReadonlyArray<RichBlock>): ReadonlyArray<RichList> {
  return blocks.flatMap((block) => {
    if (block.type !== "list") return [];
    const inside = block.items.flatMap(numberedIn);
    return block.ordered ? [block, ...inside] : inside;
  });
}

function needsSubDots(blocks: ReadonlyArray<RichBlock>): boolean {
  return A.some(
    blocks,
    (block) =>
      block.type === "list" &&
      A.some(richRows(block), (row) => row.marker === "dot" && row.level > 1),
  );
}

export function numberedLists(blocks: ReadonlyArray<RichBlock>): NumberedLists {
  return new Map(
    numberedIn(blocks).map((list, index) => [list, `numbers-${index + 1}`]),
  );
}

/**
 * The numbering that the lists of a document need beside Word's own bullets.
 * Nothing for a document with flat bullet lists only.
 */
export function numberingOptions(
  blocks: ReadonlyArray<RichBlock>,
  numbers: NumberedLists,
): { numbering?: INumberingOptions } {
  const dots: ReadonlyArray<NumberingConfig> = needsSubDots(blocks)
    ? [
        {
          reference: SUB_DOTS,
          levels: wordLevels(
            () => ({ format: LevelFormat.BULLET, text: "\u25cf" }),
            1,
          ),
        },
      ]
    : [];
  const counted = Array.from(numbers, ([list, reference]) => ({
    reference,
    levels: wordLevels(
      (level) => ({ format: LevelFormat.DECIMAL, text: `%${level}.` }),
      list.start,
    ),
  }));
  const config = [...dots, ...counted];
  return A.isEmpty(config) ? {} : { numbering: { config } };
}

/** The sign and the indent of one line of a list. */
export function rowOptions(
  row: RichRow,
  numbers: NumberedLists,
): Pick<IParagraphOptions, "bullet" | "numbering" | "indent"> {
  if (row.marker === "none") return { indent: { left: textIndent(row.level) } };
  const level = Math.min(row.level, WORD_LEVELS) - 1;
  if (row.marker === "number") {
    const reference = numbers.get(row.list) ?? "";
    return { numbering: { reference, level } };
  }
  if (row.level === 1) return { bullet: { level: 0 } };
  return { numbering: { reference: SUB_DOTS, level } };
}
