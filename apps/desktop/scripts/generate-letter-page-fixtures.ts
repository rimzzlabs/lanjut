/**
 * Writes the fixtures of the files of a cover letter: the lines of the PDF with
 * their places, the `.docx`, and the plain text, all from the web code. Set
 * `PARITY_OUT` to a folder to also get every PDF. Run from the repository root:
 * `bun apps/desktop/scripts/generate-letter-page-fixtures.ts`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { markdownToTiptap } from "../../../packages/resume/src/interchange/markdown";
import type { CoverLetter } from "../../../packages/resume/src/letter/letter";
import { resolveLetter } from "../../../packages/resume/src/letter/resolve-letter";
import { SAMPLE_RESUMES } from "../../../packages/resume/src/samples";
import { TEMPLATES } from "../../../packages/resume/src/templates";
import type {
  Resume,
  ResumeLanguage,
} from "../../../packages/resume/src/types";
import { loadTakumiRenderer } from "../../web/scripts/load-takumi-renderer";
import { buildLetterDocx } from "../../web/src/components/letter/letter-to-docx";
import { letterToPreview } from "../../web/src/components/letter/letter-to-preview";
import { letterToText } from "../../web/src/components/letter/letter-to-text";
import { hashOf, kept, OUT, writeLines } from "./parity-files";

const webRequire = createRequire(
  join(import.meta.dirname, "../../web/package.json"),
);
const { Packer } = webRequire("docx");
const JSZip = webRequire("jszip");
const { getDocumentProxy } = webRequire("unpdf");

const AT = "2026-05-01T00:00:00.000Z";
const FILLER =
  "This sentence fills the paragraph so that it wraps over several lines of the page. ";

const RECIPIENT = {
  name: "Alex Morgan",
  role: "Head of Engineering",
  company: "Northwind",
  address: "Harbour Street 12",
};

function letterOf(parts: Partial<CoverLetter>): CoverLetter {
  return {
    id: "letter",
    schemaVersion: 1,
    resumeId: "resume",
    title: "",
    date: "2026-12-30",
    recipient: RECIPIENT,
    subjectRole: "Platform engineer",
    createdAt: AT,
    updatedAt: AT,
    ...parts,
  };
}

/** Items with sub-points, more paragraphs, and numbers that start later. */
function pointsText(index: number): string {
  const long = FILLER.repeat(2 + (index % 3));
  return [
    `- Item ${long}\n  - Sub ${long}\n    1. Deep ${long}\n       - Deepest ${long}\n  - Second sub`,
    `9. Nine ${long}\n\n   More ${long}\n   - Dot\n\n   After ${long}\n10. Ten\n    1. One\n\n       Under one`,
    "- First\n-\n  - Lone\n- Last",
  ].join("\n\n");
}

const LETTERS: Record<string, CoverLetter> = {
  template: letterOf({}),
  list: letterOf({
    recipient: { ...RECIPIENT, role: " ", address: "" },
    body: markdownToTiptap(
      "A **bold**, an *italic*, and a [linked](https://lanjut.org/x?a=1&b=2) word & a <tag>.\n\n- One item\n- **Two** items that say much more, so that this line of the list wraps to a second line under its own text.\n\n1. First\n2. Second\n\nLast words.",
    ),
  }),
  long: letterOf({
    body: markdownToTiptap(
      Array.from(
        { length: 12 },
        (_, index) => `START${index} ${FILLER.repeat(5)}END${index}`,
      ).join("\n\n"),
    ),
  }),
  giant: letterOf({
    body: markdownToTiptap(
      Array.from({ length: 1400 }, (_, index) => `w${index}`).join(" "),
    ),
  }),
  // The sub-points come to the end of the page at another place in each one.
  ...Object.fromEntries(
    Array.from({ length: 6 }, (_, index) => [
      `points${index}`,
      letterOf({
        body: markdownToTiptap(
          `${FILLER.repeat(25 + index)}\n\n${pointsText(index)}`,
        ),
      }),
    ]),
  ),
  unsigned: letterOf({
    date: "",
    recipient: { name: "", role: "", company: " Acme ", address: "" },
    subject: "",
    closing: "",
    signature: "Only a name",
    body: markdownToTiptap("Short."),
  }),
  empty: letterOf({
    date: "",
    recipient: { name: "", role: " ", company: "", address: "" },
    subject: " ",
    greeting: "",
    closing: "",
    signature: " ",
    body: markdownToTiptap(""),
  }),
};

const LOOKS: Record<string, Partial<Resume>> = {
  loose: { lineHeight: 2, bodyScale: 1.2, nameScale: 1.2, letterSpacing: 0.5 },
  dense: {
    lineHeight: 1.2,
    bodyScale: 0.8,
    titleScale: 0.8,
    letterSpacing: -0.5,
    font: "lora",
    sectionSpacing: 40,
  },
};

interface Case {
  letter: string;
  language: ResumeLanguage;
  template: string;
  look?: string;
}

const LANGUAGES = Object.keys(SAMPLE_RESUMES) as ResumeLanguage[];
const CASES: ReadonlyArray<Case> = [
  ...TEMPLATES.flatMap(({ id: template }) => [
    ...LANGUAGES.map((language) => ({
      letter: "template",
      language,
      template,
    })),
    ...["list", "long", "unsigned", "points1"].map((letter) => ({
      letter,
      language: "en" as const,
      template,
    })),
    ...Object.keys(LOOKS).map((look) => ({
      letter: "list",
      language: "en" as const,
      template,
      look,
    })),
  ]),
  ...["awal", "klasik", "kode"].map((template) => ({
    letter: "giant",
    language: "en" as const,
    template,
  })),
  ...["awal", "klasik", "jurnal"].flatMap((template) =>
    [0, 2, 3, 4, 5].map((index) => ({
      letter: `points${index}`,
      language: "en" as const,
      template,
    })),
  ),
  { letter: "list", language: "zh", template: "awal" },
  { letter: "list", language: "zh", template: "jurnal", look: "dense" },
  { letter: "empty", language: "en", template: "awal" },
];

function resumeOf(item: Case): Resume {
  return {
    ...SAMPLE_RESUMES[item.language],
    templateId: item.template,
    ...(item.look ? LOOKS[item.look] : {}),
  } as Resume;
}

/** The lines of a page: the left edge, the baseline, and the letters. */
type Line = [number, number, string];

const PX = 0.75;
const PAGE_PT = 841.89;

async function linesOf(bytes: Uint8Array): Promise<Line[][]> {
  const pdf = await getDocumentProxy(new Uint8Array(bytes));
  const pages: Line[][] = [];
  for (let index = 1; index <= pdf.numPages; index += 1) {
    const page = await pdf.getPage(index);
    const { items } = await page.getTextContent();
    const lines: Line[] = [];
    for (const item of items) {
      const text = item.str.replace(/\s+/g, "");
      if (!text) continue;
      const x = item.transform[4] / PX;
      const y = (PAGE_PT - item.transform[5]) / PX;
      const line = lines.find((other) => Math.abs(other[1] - y) < 0.6);
      if (line) {
        line[0] = Math.min(line[0], x);
        line[2] += text;
      } else lines.push([x, y, text]);
    }
    pages.push(
      lines.map(([x, y, text]) => [
        Math.round(x * 10) / 10,
        Math.round(y * 10) / 10,
        text,
      ]),
    );
  }
  return pages;
}

const takumi = await loadTakumiRenderer();
const PDFS = [];
if (OUT) mkdirSync(join(OUT, "letter-pdf"), { recursive: true });
for (const item of CASES) {
  const letter = resolveLetter(LETTERS[item.letter], resumeOf(item));
  const bytes = await takumi.renderLetter({
    preview: letterToPreview(letter),
    template: item.template as never,
    readFile: takumi.readFontFile,
  });
  const name = `${item.letter}.${item.language}.${item.template}.${item.look ?? ""}`;
  if (OUT) writeFileSync(join(OUT, "letter-pdf", `${name}pdf`), bytes);
  PDFS.push({ ...item, look: item.look ?? null, pages: await linesOf(bytes) });
}
await takumi.close();

writeLines("letter-pages", [{ letters: LETTERS, looks: LOOKS }, ...PDFS]);

const BODY = /(?<=<w:body>).*(?=<w:sectPr>)/s;

async function docxOf(letter: ReturnType<typeof resolveLetter>) {
  const document = buildLetterDocx(letterToPreview(letter));
  const zip = await JSZip.loadAsync(await Packer.toBuffer(document));
  const text = (name: string): Promise<string> =>
    zip.file(name).async("string");
  const body = (await text("word/document.xml")).match(BODY)?.[0] ?? "";
  const rels = await text("word/_rels/document.xml.rels");
  // The library makes a random id for each link and picture.
  const ids = [
    ...new Set(
      [...body.matchAll(/r:(?:id|embed)="([^"]+)"/g)].map((m) => m[1]),
    ),
  ];
  const plain = (xml: string) =>
    ids.reduce(
      (all, id, index) => all.replaceAll(`"${id}"`, `"rIdLink${index + 1}"`),
      xml,
    );
  const lists = await text("word/numbering.xml");
  return { body: plain(body), rels: plain(rels), lists };
}

writeLines(
  "letter-files",
  await Promise.all(
    LANGUAGES.flatMap((language) =>
      Object.entries(LETTERS).map(async ([name, stored]) => {
        const letter = resolveLetter(stored, SAMPLE_RESUMES[language]);
        const { body, rels, lists } = await docxOf(letter);
        const file = `${name}.${language}`;
        return {
          letter: name,
          language,
          text: letterToText(letterToPreview(letter)),
          body: kept("letter-docx", `${file}.xml`, body),
          rels: hashOf(rels),
          lists: kept("letter-docx", `${file}.lists`, lists),
        };
      }),
    ),
  ),
);
process.exit(0);
