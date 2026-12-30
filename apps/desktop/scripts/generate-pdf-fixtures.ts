/**
 * Writes the fixtures of the PDF import from the web code: PDFs that the web
 * app exports, the text that it reads from them, and the résumés that it makes
 * of the text. Set `PARITY_OUT` to a folder to also get every PDF.
 * Run from the repository root, after an install:
 * `bun apps/desktop/scripts/generate-pdf-fixtures.ts`.
 */
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { extractPdfText } from "../../../packages/resume/src/import/extract";
import { parseResumeText } from "../../../packages/resume/src/import/parse";
import { TEMPLATES } from "../../../packages/resume/src/templates";
import type { Resume } from "../../../packages/resume/src/types";
import { loadTakumiRenderer } from "../../web/scripts/load-takumi-renderer";
import { resumeToPreview } from "../../web/src/components/editor/resume-to-preview";
import { resumeToText } from "../../web/src/components/editor/resume-to-text";
import {
  CASES,
  createRandom,
  hashOf,
  OUT,
  PARITY,
  writeLines,
} from "./parity-files";
import { randomPdf } from "./random-pdfs";

function shown(resume: Resume, leftovers: ReadonlyArray<string>) {
  return {
    header: resume.header.fields,
    links: (resume.header.links ?? []).map((link) => [link.platform, link.url]),
    sections: resume.sections.map((section) => ({
      type: section.type,
      title: section.title,
      variant: section.variant ?? null,
      entries: section.entries.map((entry) => entry.fields),
    })),
    leftovers,
  };
}

// --- Texts that no Lanjut template prints ------------------------------------

const random = createRandom(11);
const pick = <T>(values: ReadonlyArray<T>): T => values[random(values.length)];

const SAMPLE_LINES = CASES.flatMap(([, resume]) =>
  resumeToText(resumeToPreview(resume)).split("\n"),
);
const HEADINGS = SAMPLE_LINES.filter(
  (line) => line.length > 3 && line === line.toUpperCase() && !/\d/.test(line),
);
const ODD_LINES = [
  "",
  "   ",
  "Rizki Citra",
  "欧阳晓雯",
  "林晓雯",
  "GitHub | LinkedIn | Portfolio",
  "Portfolio",
  "rizki.dev · github.com/rizki · Jakarta, DKI",
  "Jakarta, Indonesia",
  "me@example.com | +62 812-3456-7890 | https://www.linkedin.com/in/me?x=1",
  "Website: https://example.com/a(b).",
  "Built with next.js and Socket.IO, see www.example.org/x, or (http://a.b/c).",
  "youtube.com/@channel",
  "Senior Engineer 2019 – Present",
  "Acme Corp, San Francisco, CA Mar 2022 - Now",
  "Studio Elbe, Hamburg",
  "Unicamp, Instituto de Geociências, Campinas, Brasil",
  "Trader Joe's Co., Boulder, CO",
  "Acme, Inc.",
  "Jan. 2020 — Févr. 2021",
  "Août 2016 – aujourd'hui",
  "juin 2016 - juil. 2017",
  "2019年8月 – 至今",
  "2019.13 – 2020.00",
  "2016/03 – 2018/10",
  "mantenedora 2020 - 2021",
  "Packaging Design 2023",
  "1999--2001",
  "软件工程师（实习）",
  "北京，广东",
  "• Migration eines Monolithen mit einem Rückgang der",
  "Produktionsstörungen um 40 %.",
  "• Bereitschafts-",
  "Handbücher",
  "hyphen-",
  "ated words",
  "40 % moins",
  "- a dash bullet and",
  "SQL and Power BI",
  "* star https://x.dev/y, end",
  "PRESIDENT 2016 – 2018",
  "PUBLICATIONS AND TALKS",
  "AWS",
  "O'NEIL AWARDS",
  "Publications and Talks",
  "Department for Education",
  "Bahasa Jepang",
  "Selected Work",
  "获奖经历",
  "Berufserfahrung",
  "Languages",
  "English Native French Langue maternelle Go",
  "Python: Avancé, Rust — Expert; SQL",
  "Penutur asli, Fließend",
  "AWS Certified Developer – Associate",
  "TensorFlow Certification Program",
  "Amazon Web Services",
  "https://verify.example.com/abc",
  "数据分析平台负责人，带领六人团队完成从零到一的建设并持续优化各项核心指标以及平台稳定性",
  "，并推动落地",
  "a\u00a0b\u3000c\ufeff",
  "\u00b2 \u0130stanbul 🎉 ﬁn",
];
const STYLES = ["f1 10", "f1 10", "f2 14", "f3 10.5", ""];

function randomText() {
  const own = Array.from({ length: 4 + random(28) }, () => {
    const from = random(10);
    if (from < 2) return pick(HEADINGS);
    return from < 6 ? pick(ODD_LINES) : pick(SAMPLE_LINES);
  });
  const lines = own.map((line) => line.slice(0, 160).toWellFormed());
  const styled = random(2) === 0;
  const links = Array.from({ length: random(5) }, () => {
    const line = pick(lines).trim();
    const words = line.split(/\s+/);
    const start = random(words.length);
    return {
      url: pick([
        "https://github.com/x/y",
        "mailto:a@b.co?subject=x",
        "tel:+62812345678",
        "https://www.linkedin.com/in/jane",
        "example.com/z",
        "javascript:alert",
      ]),
      label: words.slice(start, start + 1 + random(4)).join(" "),
      line: random(3) === 0 ? "" : line,
    };
  });
  return {
    text: lines.join("\n"),
    links,
    lineStyles: styled
      ? Object.fromEntries(lines.map((line) => [line.trim(), pick(STYLES)]))
      : {},
    source: random(3) === 0 ? pick(TEMPLATES).id : undefined,
  };
}

const RANDOM_COUNT = Number(process.env.RANDOM_COUNT ?? 400);
writeLines(
  "import-texts",
  Array.from({ length: RANDOM_COUNT }, () => {
    const read = randomText();
    const { resume, leftovers } = parseResumeText(
      read.text,
      { title: "Import", language: "en", templateId: "awal" },
      read.links,
      read.source,
      read.lineStyles,
    );
    const result = JSON.stringify(shown(resume, leftovers));
    return { ...read, hash: hashOf(result), result: OUT && result };
  }),
);

// --- PDFs that other apps could have written --------------------------------

const PDF_COUNT = Number(process.env.PDF_COUNT ?? 150);
const written = [];
for (let index = 0; index < PDF_COUNT; index += 1) {
  const pdf = randomPdf();
  const read = await extractPdfText(
    Uint8Array.from(Buffer.from(pdf, "latin1")),
  );
  // Rust has no half characters, so both sides write a mark for one.
  const whole = JSON.stringify(read).replace(
    /\\ud[89a-f][\da-f]{2}/g,
    "\ufffd",
  );
  written.push({ pdf, read: JSON.parse(whole) });
}
writeLines("import-pdfs", written);

// --- Whole PDFs --------------------------------------------------------------

/** What the web app reads from a PDF, and makes of it. */
async function readBack(bytes: Uint8Array, language: string) {
  const read = await extractPdfText(bytes.slice());
  if (!read.ok) return { read };
  const { resume, leftovers } = parseResumeText(
    read.text,
    {
      title: "Import",
      language: language as Resume["language"],
      templateId: "awal",
    },
    read.links,
    read.source,
    read.lineStyles,
  );
  return { read, parsed: shown(resume, leftovers) };
}

async function writeRead(at: string, bytes: Uint8Array, language: string) {
  const { read, parsed } = await readBack(bytes, language);
  writeFileSync(`${at}.read.json`, JSON.stringify(read));
  if (parsed) writeFileSync(`${at}.parsed.json`, JSON.stringify(parsed));
}

/** One sample of each language, each in a template of its own. */
const KEPT_PDFS = [
  "en.ketat",
  "id.awal",
  "fr.garis",
  "es.tebal",
  "de.kode",
  "pt.anggun",
  "zh.klasik",
  "hard.segar",
];

/** The PDFs of the web app: the kept ones, or every sample in every template. */
async function writeWebPdfs(folder: string | undefined) {
  const takumi = await loadTakumiRenderer();
  const lines = [];
  mkdirSync(join(PARITY, "pdf"), { recursive: true });
  for (const [name, resume] of CASES) {
    for (const template of TEMPLATES) {
      const id = `${name}.${template.id}`;
      const isKept = KEPT_PDFS.includes(id);
      if (!folder && !isKept) continue;
      const pdf = await takumi.render({
        preview: resumeToPreview(resume),
        template: template.id,
        readFile: takumi.readFontFile,
      });
      const bytes = new Uint8Array(pdf);
      if (folder) {
        writeFileSync(join(folder, `${id}.pdf`), bytes);
        await writeRead(join(folder, id), bytes, resume.language);
      }
      if (isKept) {
        writeFileSync(join(PARITY, "pdf", `${id}.pdf`), bytes);
        const language = resume.language;
        lines.push({
          name: id,
          language,
          ...(await readBack(bytes, language)),
        });
      }
    }
  }
  await takumi.close();
  writeLines("import-web-pdfs", lines);
}

// `READ_ONLY` keeps the PDFs that are in the folder, such as the ones of the
// desktop app, and only writes what the web app reads from them.
const folder = OUT && join(OUT, "pdf");
if (folder) mkdirSync(folder, { recursive: true });
if (!process.env.READ_ONLY) await writeWebPdfs(folder);
if (folder && process.env.READ_ONLY) {
  for (const file of readdirSync(folder).filter((name) =>
    name.endsWith(".pdf"),
  )) {
    const at = join(folder, file.slice(0, -4));
    const language = file.split(".").at(-3) ?? "en";
    const bytes = new Uint8Array(readFileSync(`${at}.pdf`));
    await writeRead(at, bytes, language === "hard" ? "id" : language);
  }
}
