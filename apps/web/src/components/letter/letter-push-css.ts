import { A, pipe } from "@mobily/ts-belt";
import type { LetterCut, LetterPush } from "@/lib/letter-flow";
import type { BodyPath } from "./letter-measure";

export interface BodyPush {
  path: BodyPath;
  push: LetterPush;
}

function selectorOf(scope: string, path: BodyPath): string {
  return pipe(
    path,
    A.map((index) => ` > :nth-child(${index + 1})`),
    A.join(""),
    (steps) => `${scope} .letter-body${steps}`,
  );
}

/**
 * A float as wide as the page whose shape is only the rooms between pages, so
 * the lines of a long paragraph go around them.
 */
function cutRule(selector: string, cuts: ReadonlyArray<LetterCut>): string {
  const bands = pipe(
    cuts,
    A.map((cut) => {
      const end = cut.at + cut.room;
      return `0 ${cut.at}px, 100% ${cut.at}px, 100% ${end}px, 0 ${end}px`;
    }),
    A.join(", "),
  );
  const height = A.reduce(cuts, 0, (last, cut) =>
    Math.max(last, cut.at + cut.room),
  );
  return `${selector}::before{content:"";float:left;width:100%;height:${height}px;shape-outside:polygon(${bands});pointer-events:none}`;
}

/**
 * The page breaks inside the body, as rules by position. The printed text and
 * its editor have the same paragraphs in the same places, so one rule moves
 * both, and the breaks never go into the text itself.
 */
export function letterPushCss(
  scope: string,
  pushes: ReadonlyArray<BodyPush>,
): string {
  return pipe(
    pushes,
    A.map((item) => {
      const selector = selectorOf(scope, item.path);
      const { before, cuts } = item.push;
      const pad = before > 0 ? `${selector}{padding-top:${before}px}` : "";
      return A.isEmpty(cuts) ? pad : `${pad}${cutRule(selector, cuts)}`;
    }),
    A.join(""),
  );
}
