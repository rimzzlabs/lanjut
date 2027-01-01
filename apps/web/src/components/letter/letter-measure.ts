import { A } from "@mobily/ts-belt";
import type { LetterUnit } from "@/lib/letter-flow";

const LISTS = ":scope > ul, :scope > ol";

/** The place of a paragraph or a list item among the children of the body. */
export type BodyPath = ReadonlyArray<number>;

export interface MeasuredUnit extends LetterUnit {
  /** The block, or the paragraph of the body, that a push moves. */
  target: { block: string } | { body: BodyPath };
}

function childIndex(element: Element): number {
  return Array.from(element.parentElement?.children ?? []).indexOf(element);
}

function bodyPath(element: Element): BodyPath {
  const parent = element.parentElement;
  if (!parent || parent.matches(".letter-body")) return [childIndex(element)];
  return A.append(bodyPath(parent), childIndex(element));
}

/** The end of an item without its sub-list. */
function ownBottom(element: Element): number {
  const subList = element.querySelector(LISTS);
  const { top, height } = (
    subList?.previousElementSibling ?? element
  ).getBoundingClientRect();
  return top + height;
}

/** The end of the first sub-point of the deepest level that starts here. */
function keepBottom(element: Element): number {
  const first = element.querySelector(":scope > :is(ul, ol) > li");
  return first ? keepBottom(first) : ownBottom(element);
}

/**
 * Whether a page break goes around an element of the body: an item, or a
 * paragraph that no item measures with its first lines.
 */
function isBodyUnit(element: Element): boolean {
  const parent = element.parentElement;
  if (element.tagName === "LI" || parent?.tagName !== "LI") return true;
  const list = parent.querySelector(LISTS);
  return list !== null && childIndex(list) < childIndex(element);
}

function lineHeightOf(element: Element): number {
  return Number.parseFloat(getComputedStyle(element).lineHeight) || 16;
}

/** Measures the hidden copy of the letter, in which no page ends. */
export function measureLetter(layer: HTMLElement): ReadonlyArray<MeasuredUnit> {
  const origin = layer.getBoundingClientRect().top;
  const measured = (
    element: Element,
    target: MeasuredUnit["target"],
  ): MeasuredUnit => {
    const { top } = element.getBoundingClientRect();
    const height = ownBottom(element) - top;
    return {
      target,
      top: top - origin,
      height,
      keep: keepBottom(element) - top,
      lineHeight: lineHeightOf(element),
    };
  };
  const blocks = Array.from(
    layer.querySelectorAll<HTMLElement>("[data-letter-block]"),
  );
  return A.flatMap(blocks, (block) => {
    const parts = A.filter(
      Array.from(block.querySelectorAll(".letter-body p, .letter-body li")),
      isBodyUnit,
    );
    if (A.isEmpty(parts)) {
      return [measured(block, { block: block.dataset.letterBlock ?? "" })];
    }
    return A.map(parts, (part) => measured(part, { body: bodyPath(part) }));
  });
}
