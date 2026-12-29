// CommonMark lets `**` close only before a space or punctuation when the
// text inside ends in punctuation, so `**85%**的` stays as text with its stars.
// Chinese, Japanese, and Korean put no space between words, so a letter of
// those scripts next to the stars counts as that boundary here, as in the
// CJK-friendly emphasis rule that other Markdown parsers adopt. Text with no
// such letter next to the stars reads as before.

interface DelimiterScan {
  can_open: boolean;
  can_close: boolean;
  length: number;
}

interface InlineState {
  src: string;
  posMax: number;
  scanDelims(start: number, canSplitWord: boolean): DelimiterScan;
}

type InlineStateClass = new (...args: never[]) => InlineState;

/** The part of markdown-exit that the rule replaces. */
export interface InlineParserHost {
  inline: { State: InlineStateClass };
}

const CJK_LETTER =
  /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]/u;
// CommonMark counts both punctuation and symbols as punctuation.
const PUNCTUATION = /[\p{P}\p{S}]/u;
const WHITESPACE = /[\t\n\v\f\r \u00a0\u1680\u2000-\u200a\u202f\u205f\u3000]/u;

function isLowSurrogate(code: number): boolean {
  return code >= 0xdc00 && code <= 0xdfff;
}

function charBefore(src: string, at: number): string {
  if (at <= 0) return " ";
  const start =
    at >= 2 && isLowSurrogate(src.charCodeAt(at - 1)) ? at - 2 : at - 1;
  return String.fromCodePoint(src.codePointAt(start) ?? 32);
}

function charAfter(src: string, at: number, max: number): string {
  if (at >= max) return " ";
  return String.fromCodePoint(src.codePointAt(at) ?? 32);
}

interface Neighbors {
  last: string;
  next: string;
}

function cjkScan(
  scanned: DelimiterScan,
  neighbors: Neighbors,
  canSplitWord: boolean,
): DelimiterScan {
  const { last, next } = neighbors;
  const lastCjk = CJK_LETTER.test(last);
  const nextCjk = CJK_LETTER.test(next);
  if (!lastCjk && !nextCjk) return scanned;
  const lastPunct = PUNCTUATION.test(last);
  const nextPunct = PUNCTUATION.test(next);
  const lastSpace = WHITESPACE.test(last);
  const nextSpace = WHITESPACE.test(next);
  const leftFlanking =
    !nextSpace && (!nextPunct || lastSpace || lastPunct || lastCjk);
  const rightFlanking =
    !lastSpace && (!lastPunct || nextSpace || nextPunct || nextCjk);
  return {
    length: scanned.length,
    can_open: leftFlanking && (canSplitWord || !rightFlanking || lastPunct),
    can_close: rightFlanking && (canSplitWord || !leftFlanking || nextPunct),
  };
}

/** A markdown-exit plugin: emphasis next to a CJK letter follows the CJK rule. */
export function cjkFriendlyEmphasis(md: InlineParserHost): void {
  const Base = md.inline.State;
  // markdown-exit takes its inline state class from this field, so a subclass
  // is the one way to change how it scans `*` and `_`.
  md.inline.State = class extends Base {
    override scanDelims(start: number, canSplitWord: boolean): DelimiterScan {
      const scanned = super.scanDelims(start, canSplitWord);
      const neighbors = {
        last: charBefore(this.src, start),
        next: charAfter(this.src, start + scanned.length, this.posMax),
      };
      return cjkScan(scanned, neighbors, canSplitWord);
    }
  };
}
