import { A, D, G, O, pipe, S } from "@mobily/ts-belt";
import { MATCH_STOP_WORDS } from "./match-stop-words";

/** One word or two-word phrase from a posting. */
export interface MatchTerm {
  /** The compared form: lower case, no accents, no plural `s`. */
  key: string;
  /** The term as the posting first writes it, in lower case. */
  label: string;
  /** How often the posting repeats it, at most `MAX_WEIGHT`. */
  weight: number;
}

export interface MatchReport {
  /** The weighted share of the posting's terms that the résumé holds, 0 to 100. */
  score: number;
  matched: ReadonlyArray<MatchTerm>;
  /** Heaviest first; ties keep the posting's order. */
  missing: ReadonlyArray<MatchTerm>;
}

interface Token {
  key: string;
  label: string;
}

/** A stop word or a mark between two words: no phrase spans it. */
type Slot = Token | "break";

/** A term the posting repeats more than this counts no more. */
const MAX_WEIGHT = 3;

/** A phrase counts only when the posting uses it this often. */
const MIN_PHRASE_COUNT = 2;

/**
 * A word: letters and digits, with `+` and `#` (c++, c#) and dots inside it
 * (node.js) kept.
 */
const WORD = /[\p{L}\p{N}](?:[\p{L}\p{N}+#]|\.(?=[\p{L}\p{N}]))*/gu;

/** Marks that end a phrase: punctuation, bullets, line breaks, a full stop. */
const PHRASE_BREAK = /[,;:!?()[\]{}\n\r\t|•·/"]+|\.(?=\s|$)/u;

const MARKS = /\p{M}/gu;

function stem(word: string): string {
  if (/[\d+#.]/.test(word) || S.length(word) <= 3) return word;
  if (S.endsWith(word, "ies") && S.length(word) > 4) {
    return `${S.slice(word, 0, -3)}y`;
  }
  const plural =
    S.endsWith(word, "s") &&
    !S.endsWith(word, "ss") &&
    !S.endsWith(word, "us") &&
    !S.endsWith(word, "is");
  return plural ? S.slice(word, 0, -1) : word;
}

function toSlot(word: string): Slot {
  const bare = S.replaceByRe(word.normalize("NFKD"), MARKS, "");
  if (S.length(bare) < 2 || /^\d+\+?$/.test(bare)) return "break";
  if (MATCH_STOP_WORDS.has(bare)) return "break";
  const key = stem(bare);
  if (MATCH_STOP_WORDS.has(key)) return "break";
  return { key, label: word };
}

function isToken(slot: Slot): slot is Token {
  return slot !== "break";
}

/** The words of one stretch of text between two phrase breaks. */
function phraseSlots(phrase: string): ReadonlyArray<Slot> {
  const words = phrase.match(WORD) ?? [];
  return A.append(A.map(words, toSlot), "break");
}

function slotsOf(text: string): ReadonlyArray<Slot> {
  return pipe(
    S.splitByRe(S.toLowerCase(text), PHRASE_BREAK),
    A.filter(G.isString),
    A.map(phraseSlots),
    A.flat,
  );
}

function wordsOf(slots: ReadonlyArray<Slot>): ReadonlyArray<Token> {
  return A.filter(slots, isToken);
}

function phrasesOf(slots: ReadonlyArray<Slot>): ReadonlyArray<Token> {
  return pipe(
    A.zip(slots, A.drop(slots, 1)),
    A.filterMap(([first, second]) =>
      isToken(first) && isToken(second)
        ? O.Some({
            key: `${first.key} ${second.key}`,
            label: `${first.label} ${second.label}`,
          })
        : O.None,
    ),
  );
}

function countTerms(
  tokens: ReadonlyArray<Token>,
  minCount: number,
): ReadonlyArray<MatchTerm> {
  return pipe(
    A.groupBy(tokens, (token) => token.key),
    D.values,
    A.filter((group) => A.length(group) >= minCount),
    A.map((group) => ({
      key: group[0].key,
      label: group[0].label,
      weight: Math.min(A.length(group), MAX_WEIGHT),
    })),
  );
}

function totalWeight(terms: ReadonlyArray<MatchTerm>): number {
  return A.reduce(terms, 0, (sum, term) => sum + term.weight);
}

/**
 * How well a résumé covers a job posting. Each word of the posting, and each
 * two-word phrase it repeats, counts by how often the posting uses it, and the
 * score is the share of that weight the résumé's text holds. It runs on the
 * device only and is derived each time, never stored. A posting with no words
 * left after the stop words gives no score.
 */
export function matchPosting(
  posting: string,
  resumeText: string,
): O.Option<MatchReport> {
  const postingSlots = slotsOf(posting);
  const terms = A.concat(
    countTerms(wordsOf(postingSlots), 1),
    countTerms(phrasesOf(postingSlots), MIN_PHRASE_COUNT),
  );
  const total = totalWeight(terms);
  if (total === 0) return O.None;

  const resumeSlots = slotsOf(resumeText);
  const held = new Set(
    pipe(
      A.concat(wordsOf(resumeSlots), phrasesOf(resumeSlots)),
      A.map((token) => token.key),
    ),
  );
  const matched = A.filter(terms, (term) => held.has(term.key));
  const missing = pipe(
    terms,
    A.reject((term) => held.has(term.key)),
    A.sort((a, b) => b.weight - a.weight),
  );

  return O.Some({
    score: Math.round((totalWeight(matched) / total) * 100),
    matched,
    missing,
  });
}
