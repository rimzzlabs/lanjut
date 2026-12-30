/**
 * Writes what the web's search makes of the same texts and titles, for
 * `tests/search.rs`. Run it again when that code changes:
 * `bun apps/desktop/scripts/generate-search-fixtures.ts`.
 */
import { filterResumeIndex } from "../../../packages/resume/src/search";
import { searchable } from "../../../packages/resume/src/text";
import { createRandom, writeLines } from "./parity-files";

const PIECES = [
  ..."abcde rsume",
  "é",
  "e\u0301",
  "Å",
  "ñ",
  "ß",
  "İ",
  "Σ",
  "ÿ",
  "^",
  "`",
  "´",
  "ー",
  "カ",
  "が",
  "कि",
  "का",
  "क्",
  "حَ",
  "漢",
  "한",
  "👨",
  "\u00a0",
  "\ufeff",
  "\u0085",
];

/** Each sign that a search leaves out, as ranges of code points. */
function droppedSigns(): ReadonlyArray<ReadonlyArray<number>> {
  const ranges: Array<[number, number]> = [];
  for (let code = 0; code < 0x110000; code += 1) {
    if (code >= 0xd800 && code < 0xe000) continue;
    if (searchable(String.fromCodePoint(code)) !== "") continue;
    const last = ranges.at(-1);
    if (last && last[1] === code - 1) last[1] = code;
    else ranges.push([code, code]);
  }
  return ranges;
}

const random = createRandom(322);
const words = (most: number) =>
  Array.from(
    { length: Math.floor(random() * most) },
    () => PIECES[Math.floor(random() * PIECES.length)],
  ).join("");

const searches = Array.from({ length: 400 }, () => {
  const titles = Array.from({ length: 8 }, () => words(14));
  const index = titles.map((title, at) => ({
    id: String(at),
    title,
    updatedAt: "",
  }));
  const query = words(7);
  return {
    query,
    titles,
    plain: searchable(query),
    found: filterResumeIndex(index, query).map((entry) => Number(entry.id)),
  };
});

writeLines("search", [{ dropped: droppedSigns() }, ...searches]);
