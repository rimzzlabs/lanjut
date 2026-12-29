import { A } from "@mobily/ts-belt";
import type { LetterUnit } from "@/lib/letter-flow";

/** The parts of the body that a page break goes around. */
const BODY_UNITS = ":scope .letter-body > p, :scope .letter-body > * > li";

/** The place of a paragraph or a list item among the children of the body. */
export type BodyPath = ReadonlyArray<number>;

export interface MeasuredUnit extends LetterUnit {
  /** The block, or the paragraph of the body, that a push moves. */
  target: { block: string } | { body: BodyPath };
}

export interface MeasuredLetter {
  units: ReadonlyArray<MeasuredUnit>;
  /** The height of the lines that only hold a placeholder. */
  blank: number;
}

function childIndex(element: Element): number {
  return Array.from(element.parentElement?.children ?? []).indexOf(element);
}

function bodyPath(element: Element): BodyPath {
  if (element.tagName !== "LI" || !element.parentElement) {
    return [childIndex(element)];
  }
  return [childIndex(element.parentElement), childIndex(element)];
}

function lineHeightOf(element: Element): number {
  return Number.parseFloat(getComputedStyle(element).lineHeight) || 16;
}

/** Measures the hidden copy of the letter, in which no page ends. */
export function measureLetter(layer: HTMLElement): MeasuredLetter {
  const origin = layer.getBoundingClientRect().top;
  const measured = (
    element: Element,
    target: MeasuredUnit["target"],
  ): MeasuredUnit => {
    const { top, height } = element.getBoundingClientRect();
    return {
      target,
      top: top - origin,
      height,
      lineHeight: lineHeightOf(element),
    };
  };
  const blocks = Array.from(
    layer.querySelectorAll<HTMLElement>("[data-letter-block]"),
  );
  const units = A.flatMap(blocks, (block) => {
    const parts = Array.from(block.querySelectorAll(BODY_UNITS));
    if (A.isEmpty(parts)) {
      return [measured(block, { block: block.dataset.letterBlock ?? "" })];
    }
    return A.map(parts, (part) => measured(part, { body: bodyPath(part) }));
  });
  const blank = A.reduce(
    Array.from(layer.querySelectorAll("[data-letter-blank]")),
    0,
    (sum, line) => sum + line.getBoundingClientRect().height,
  );
  return { units, blank };
}
