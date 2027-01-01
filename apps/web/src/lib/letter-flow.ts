import { A } from "@mobily/ts-belt";

/** A part of a letter that a page break goes around: a block, a paragraph, or a list item. */
export interface LetterUnit {
  /** Its place in the flow when no page ends. */
  top: number;
  height: number;
  /** The height with the first sub-point, which must not start the next page. */
  keep?: number;
  lineHeight: number;
}

/** Room that a paragraph longer than a page leaves between two of its lines. */
export interface LetterCut {
  /** Below the top of the paragraph, with the earlier cuts counted in. */
  at: number;
  room: number;
}

/** What moves a unit past the page breaks. */
export interface LetterPush {
  before: number;
  cuts: ReadonlyArray<LetterCut>;
}

export interface LetterFlow {
  pushes: ReadonlyArray<LetterPush>;
  pages: number;
}

interface FlowParams {
  units: ReadonlyArray<LetterUnit>;
  /** The printable height of a page. */
  budget: number;
  /** From the last line of a page to the first of the next one. */
  jump: number;
}

/** A rounded height can stand a fraction of a pixel over the page's end. */
const SLACK = 0.5;

interface CutParams extends Omit<FlowParams, "units"> {
  top: number;
  height: number;
  lineHeight: number;
}

/** Breaks a paragraph that no page can hold between its lines. */
function cutLines(params: CutParams): ReadonlyArray<LetterCut> {
  const { budget, jump, lineHeight } = params;
  const stride = budget + jump;
  const next = (
    line: number,
    y: number,
    cuts: ReadonlyArray<LetterCut>,
  ): ReadonlyArray<LetterCut> => {
    const end = Math.floor(y / stride) * stride + budget;
    const fits = Math.max(0, Math.floor((end - y + SLACK) / lineHeight));
    const left = params.height - (line + fits) * lineHeight;
    if (left <= SLACK) return cuts;
    const at = y + fits * lineHeight;
    const start = end + jump;
    const cut = { at: at - params.top, room: start - at };
    return next(line + fits, start, A.append(cuts, cut));
  };
  return next(0, params.top, []);
}

/**
 * Where each part of a letter goes when its flow crosses the end of a page.
 * A part that fits on one page stays whole and starts the next page. A longer
 * paragraph breaks between two lines. Nothing changes its order.
 */
export function flowLetter(params: FlowParams): LetterFlow {
  const { budget, jump } = params;
  const stride = budget + jump;
  const start = {
    shift: 0,
    bottom: 0,
    pushes: [] as ReadonlyArray<LetterPush>,
  };
  const placed = A.reduce(params.units, start, (state, unit) => {
    const y = unit.top + state.shift;
    const page = Math.floor(y / stride);
    const end = page * stride + budget;
    const isPast = y >= end - SLACK;
    const isTall = unit.height > budget + SLACK;
    const hasNoLine = y + unit.lineHeight > end + SLACK;
    const kept = Math.max(unit.height, unit.keep ?? 0);
    const needed = kept > budget ? unit.height : kept;
    const crosses = y + needed > end + SLACK;
    const moves = isPast || (crosses && (!isTall || hasNoLine));
    const before = moves ? end + jump - y : 0;
    const cuts = isTall
      ? cutLines({ ...unit, top: y + before, budget, jump })
      : [];
    const room = A.reduce(cuts, 0, (sum, cut) => sum + cut.room);
    return {
      shift: state.shift + before + room,
      bottom: y + before + unit.height + room,
      pushes: A.append(state.pushes, { before, cuts }),
    };
  });
  return {
    pushes: placed.pushes,
    pages: Math.max(1, Math.ceil((placed.bottom - SLACK) / stride)),
  };
}
