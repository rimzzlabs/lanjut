import { inflateSync } from "node:zlib";
import { SAMPLE_RESUMES } from "@lanjut/resume";
import { markdownToTiptap } from "@lanjut/resume/interchange/markdown";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import { resolveLetter } from "@lanjut/resume/letter/resolve-letter";
import {
  type RichBlock,
  tiptapToRichBlocks,
} from "@lanjut/resume/rich-content";
import { TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { A, O, pipe, S } from "@mobily/ts-belt";
import { getDocumentProxy } from "unpdf";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import { letterToPreview } from "@/components/letter/letter-to-preview";
import { FONTS } from "@/lib/fonts";
import {
  loadTakumiRenderer,
  type TakumiRenderer,
} from "./load-takumi-renderer";

/** Numbers of one to three digits, at each level. */
const NUMBERS = `9. Item-1
10. Item-2
    9. Item-3
    10. Item-4
        99. Item-5
        100. Item-6

Between

99. Item-7
100. Item-8`;

/** The same lines with dots. A dot always fits, so it shows where a text goes. */
const DOTS = S.replaceByRe(NUMBERS, /\d+\./g, "-");

const MARKS = 8;

/** The least room between a number and its text, in points. */
const LEAST_GAP = 3;

/** Two places that differ by less are one place. */
const SAME = 0.1;

/** The ends of what the editor offers for the text. */
const SMALLEST = { bodyScale: 0.8, letterSpacing: 0 };
const LARGEST = { bodyScale: 1.2, letterSpacing: 0.5 };

interface NumberCase {
  kind: "resume" | "letter";
  template: TemplateId;
  size: typeof LARGEST;
  font: string | null;
}

const KINDS: ReadonlyArray<NumberCase["kind"]> = ["resume", "letter"];

const CASES: ReadonlyArray<NumberCase> = [
  ...A.flatMap(KINDS, (kind) => [
    { kind, template: "awal" as const, font: null, size: SMALLEST },
    ...A.map(TEMPLATES, (summary) => ({
      kind,
      template: summary.id,
      font: null,
      size: LARGEST,
    })),
  ]),
  ...A.map(FONTS, (font) => ({
    kind: "letter" as const,
    template: "awal" as const,
    font: font.id,
    size: LARGEST,
  })),
];

function blocksOf(markdown: string): ReadonlyArray<RichBlock> {
  return tiptapToRichBlocks(markdownToTiptap(markdown));
}

function renderCase(
  takumi: TakumiRenderer,
  item: NumberCase,
  markdown: string,
): Promise<Uint8Array> {
  const { kind, template, size, font } = item;
  const resume = SAMPLE_RESUMES.en;
  const look = { ...size, font };
  const options = { template, readFile: takumi.readFontFile };
  if (kind === "resume") {
    const preview = {
      ...resumeToPreview(resume),
      ...look,
      summary: blocksOf(markdown),
    };
    return takumi.render({ ...options, preview });
  }
  const letter = resolveLetter(
    createLetter({ resumeId: resume.id, date: "2026-12-30" }),
    resume,
  );
  const preview = {
    ...letterToPreview(letter),
    ...look,
    body: blocksOf(markdown),
  };
  return takumi.renderLetter({ ...options, preview });
}

interface PlacedText {
  page: number;
  text: string;
  x: number;
  y: number;
  width: number;
}

async function placedTexts(
  buffer: Uint8Array,
): Promise<ReadonlyArray<PlacedText>> {
  const pdf = await getDocumentProxy(new Uint8Array(buffer));
  const pages = await Promise.all(
    A.map(A.range(1, pdf.numPages), async (page) => {
      const content = await (await pdf.getPage(page)).getTextContent();
      return A.flatMap(content.items, (item) => {
        if (!("str" in item) || S.isEmpty(S.trim(item.str))) return [];
        const [x, y] = item.transform.slice(4) as [number, number];
        return [{ page, text: item.str, x, y, width: item.width }];
      });
    }),
  );
  return A.flat(pages);
}

/**
 * Where the page cuts off on the left. Text over that edge is in the file, and
 * it does not show, so the text of a page does not tell.
 */
function clipLeft(buffer: Uint8Array): number {
  const raw = Buffer.from(buffer).toString("latin1");
  return pipe(
    Array.from(raw.matchAll(/stream\r?\n([\s\S]*?)endstream/g)),
    A.flatMap((match) => {
      try {
        const content = inflateSync(Buffer.from(match[1], "latin1"));
        const clip = /^q\s+(-?[\d.]+) [-\d. ]+ re\s+W/.exec(
          content.toString("latin1"),
        );
        return clip ? [Number(clip[1])] : [];
      } catch {
        return [];
      }
    }),
    A.head,
    O.getWithDefault(Number.POSITIVE_INFINITY),
  );
}

async function checkCase(
  takumi: TakumiRenderer,
  item: NumberCase,
): Promise<ReadonlyArray<string>> {
  const label = `Numbers: ${item.kind} ${item.template} ${item.font ?? ""} ${item.size.bodyScale}`;
  const [numbers, dots] = await Promise.all([
    renderCase(takumi, item, NUMBERS),
    renderCase(takumi, item, DOTS),
  ]);
  const [texts, plain] = await Promise.all([
    placedTexts(numbers),
    placedTexts(dots),
  ]);
  const isMark = (text: PlacedText) => S.startsWith(text.text, "Item-");
  const expected = A.filter(plain, isMark);
  const found = A.filter(texts, isMark);
  if (A.length(found) !== MARKS || A.length(expected) !== MARKS) {
    return [`${label}: the list is not in the file`];
  }
  const moved = A.filter(A.zip(found, expected), ([text, dot]) => {
    const isSamePlace =
      Math.abs(text.x - dot.x) < SAME && Math.abs(text.y - dot.y) < SAME;
    return text.page !== dot.page || !isSamePlace;
  });
  const edge = clipLeft(numbers);
  const crowded = A.filterWithIndex(texts, (index, text) => {
    if (!/^\d+\.$/.test(text.text)) return false;
    return O.mapWithDefault(A.get(texts, index + 1), true, (next) => {
      const gap = next.x - text.x - text.width;
      const isSameLine = Math.abs(text.y - next.y) < SAME;
      return gap < LEAST_GAP || text.x < edge || !isSameLine;
    });
  });
  return [
    ...A.map(moved, ([text]) => `${label}: a number moves "${text.text}"`),
    ...A.map(crowded, (text) => `${label}: "${text.text}" has no room`),
  ];
}

/**
 * A list number of up to three digits stays whole, clear of its text, and
 * inside the page, and its line is where a dot puts it. Each template as a
 * résumé and as a letter, and each font, at the largest text.
 */
export async function runNumberChecks(): Promise<ReadonlyArray<string>> {
  const takumi = await loadTakumiRenderer();
  try {
    const errors = await Promise.all(
      A.map(CASES, (item) => checkCase(takumi, item)),
    );
    console.log(`Numbers: ${A.length(CASES)} files hold wide list numbers`);
    return A.flat(errors);
  } finally {
    await takumi.close();
  }
}
