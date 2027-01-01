/**
 * Writes the fixtures of the tracker, the exports, the interchange texts, and
 * the code mode from the web code. The large outputs are kept
 * as hashes. Set `PARITY_OUT` to a folder to also get each one whole.
 * Run from the repository root, after an install:
 * `bun apps/desktop/scripts/generate-parity-fixtures.ts`.
 */
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import {
  type Application,
  createApplication,
  withStage,
} from "../../../packages/resume/src/application";
import {
  type ProfileBackup,
  parseProfileBackup,
  profileBackupToJson,
} from "../../../packages/resume/src/backup/profile-backup";
import { planBackupImport } from "../../../packages/resume/src/backup/profile-import-plan";
import { createEmptyResume } from "../../../packages/resume/src/factory";
import { FIELD_SAMPLES } from "../../../packages/resume/src/field-samples";
import {
  applyCodeText,
  type CodeFormat,
  resumeToCodeText,
} from "../../../packages/resume/src/interchange/code-edit";
import { resumeToYaml } from "../../../packages/resume/src/interchange/yaml";
import { createLetter } from "../../../packages/resume/src/letter/create-letter";
import type { CoverLetter } from "../../../packages/resume/src/letter/letter";
import { matchPosting } from "../../../packages/resume/src/match";
import { MATCH_STOP_WORDS } from "../../../packages/resume/src/match-stop-words";
import { createProfile } from "../../../packages/resume/src/profile";
import { SAMPLE_RESUMES } from "../../../packages/resume/src/samples";
import type { Resume } from "../../../packages/resume/src/types";
import { buildAwalDocx } from "../../web/src/components/editor/docx/resume-to-docx";
import { resumeToPreview } from "../../web/src/components/editor/resume-to-preview";
import { resumeToText } from "../../web/src/components/editor/resume-to-text";
import { HARD_RESUME } from "./hard-resume";
import {
  CASES,
  CORE,
  createRandom,
  hashOf,
  kept,
  OUT,
  writeLines,
} from "./parity-files";

const webRequire = createRequire(
  join(import.meta.dirname, "../../web/package.json"),
);
const { Packer } = webRequire("docx");
const JSZip = webRequire("jszip");
const { R } = webRequire("@mobily/ts-belt");
const YAML = createRequire(
  join(import.meta.dirname, "../../../packages/resume/package.json"),
)("yaml");

const textOf = (resume: Resume) => resumeToText(resumeToPreview(resume));

// --- The tracker ------------------------------------------------------------

writeFileSync(
  join(CORE, "assets/match-stop-words.txt"),
  `${[...MATCH_STOP_WORDS].join("\n")}\n`,
);

const POSTINGS = [
  "",
  "  \n ",
  "We are looking for a strong team player with experience.",
  "Senior Frontend Engineer\n\nReact, TypeScript, and Node.js. React!\n- 5+ years of React/TypeScript\n- design systems (WCAG 2.1). Our design systems team.\n- C++ or C# is a plus",
  "Développeur React, gestion de projet. Développeur confirmé, gestion de projets",
  "Kotlin Kotlin Kotlin Kotlin Swift. analyses basis status class classes queries ties",
  "ﬁnance ①② Å Ångström İstanbul ΣΊΣΥΦΟΣ straße STRASSE",
  "数据分析 数据分析 Python 项目管理、沟通能力。Python 数据分析",
  "a.b.c .net ..x x.. node.js. e-commerce e-commerce e-commerce",
  "Gestión de proyectos, análisis de datos; análisis de datos",
  "Projektleitung (m/w/d) Qualitätssicherung Qualitätssicherung Übung",
];
const MATCHES = [
  ...POSTINGS.flatMap((posting) =>
    [SAMPLE_RESUMES.en, SAMPLE_RESUMES.zh, FIELD_SAMPLES.marketing.fr].map(
      (resume) => ({ posting, text: textOf(resume) }),
    ),
  ),
  { posting: POSTINGS[3], text: "" },
  { posting: POSTINGS[3], text: POSTINGS[3] },
];
writeLines(
  "match",
  MATCHES.map((item) => ({
    ...item,
    report: matchPosting(item.posting, item.text) ?? null,
  })),
);
// Each sample against the next one: long texts in every language.
writeLines(
  "match-samples",
  CASES.map(([name, resume], index) => {
    const [other, posting] = CASES[(index + 1) % CASES.length];
    const report = matchPosting(textOf(posting), textOf(resume));
    const score = report?.score ?? null;
    return {
      name,
      other,
      score,
      hash: kept("match", `${name}.json`, JSON.stringify(report)),
    };
  }),
);

const AT = "2026-12-01T08:00:00.000Z";
const LATER = "2026-12-05T08:00:00.000Z";
const PHOTO =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const dated = <T extends object>(item: T) => ({
  ...item,
  createdAt: AT,
  updatedAt: AT,
});
const withPhoto = (resume: Resume): Resume => ({
  ...resume,
  header: { ...resume.header, photo: PHOTO },
});
const job = (id: string, profileId: string): Application => ({
  ...dated(createApplication(profileId, id)),
  company: 'Northwind "<&>" 数据',
  role: "Platform engineer",
  resumeId: "r-en",
  letterId: "l-new",
  postingUrl: "https://jobs.example.com/platform",
  postingText: "Go, Kubernetes\nOn-call.\u2028\u0001\u007f",
  notes: "Referral\tnote",
  revision: 4,
});
const letter = (id: string, resumeId: string): CoverLetter => ({
  ...dated(createLetter({ resumeId, date: "2026-12-30", application: JOB })),
  id,
});
const JOB = { company: " Northwind ", role: "Platform engineer" };
const LETTERS: ReadonlyArray<CoverLetter> = [
  letter("l-new", "r-en"),
  {
    ...letter("l-own", "r-zh"),
    title: 'First "try" 数据',
    date: "",
    recipient: { name: "Ana", role: "CTO", company: "", address: "Lisbon" },
    subject: "",
    greeting: "Dear Ana,\u2028",
    body: SAMPLE_RESUMES.en.sections[1].entries[0].fields.description.value,
    closing: "Bye",
    signature: "",
    revision: 3,
  },
  { ...letter("l-second", "r-en"), body: { type: "doc", content: [] } },
  letter("l-orphan", "r-gone"),
];
const person = dated({
  ...createProfile("Work", "p-work"),
  header: withPhoto(SAMPLE_RESUMES.en).header,
  summary: SAMPLE_RESUMES.en.sections[0].entries[0].fields.body.value,
});
const BACKUPS = [
  {
    profile: person,
    resumes: [
      dated({ ...withPhoto(SAMPLE_RESUMES.en), id: "r-en" }),
      dated({ ...SAMPLE_RESUMES.zh, id: "r-zh" }),
      dated({ ...HARD_RESUME, id: "r-hard" }),
    ],
    letters: LETTERS,
    applications: [
      withStage(job("a-1", "p-work"), "interview", LATER),
      job("a-2", "p-work"),
      { ...dated(createApplication("p-work", "a-3")), stage: "rejected" },
    ],
  },
  {
    profile: dated(createProfile("Freelance", "p-fr")),
    resumes: [],
    letters: [],
    applications: [],
  },
] as ReadonlyArray<ProfileBackup>;
const stored = (resume: Resume) => ({ ...resume, profileId: "p-work" });
const LOCALS = [
  { profiles: [], resumes: [], letters: [], applications: [] },
  {
    profiles: [person],
    resumes: [
      { id: "r-en", updatedAt: AT },
      { id: "r-zh", updatedAt: "2025-01-01T00:00:00.000Z" },
    ],
    letters: [
      { id: "l-own", updatedAt: "2025-01-01T00:00:00.000Z" },
      { id: "l-second", updatedAt: AT },
    ],
    applications: [
      { id: "a-1", updatedAt: AT },
      { id: "a-2", updatedAt: LATER },
    ],
  },
  {
    profiles: [
      { ...person, name: "Other", updatedAt: LATER },
      { ...BACKUPS[1].profile, name: "Empty", updatedAt: LATER },
    ],
    resumes: [],
    letters: [],
    applications: [],
  },
  {
    profiles: [{ ...person, name: "Old", updatedAt: "2025-01-01T00:00:00Z" }],
    resumes: [],
    letters: [],
    applications: [],
  },
];
const FILE = profileBackupToJson(BACKUPS, LATER);
// The plans are for the backup as the web app reads it back.
const READ = R.getExn(parseProfileBackup(FILE));
writeLines("backup-write", [
  {
    backups: BACKUPS.map((backup) => ({
      ...backup,
      resumes: backup.resumes.map(stored),
    })),
    at: LATER,
    file: FILE,
    plans: LOCALS.map((local) => ({
      local,
      plans: planBackupImport(READ, local).map((plan) => ({
        action: plan.profileAction,
        add: plan.add.map((item) => item.id),
        update: plan.update.map((item) => item.id),
        keep: plan.keep,
        letters: plan.letters.map((item) => item.id),
        applications: plan.applications.map((item) => item.id),
      })),
    })),
  },
]);

// --- DOCX -------------------------------------------------------------------

// The library gives each link and picture a random id. The order they appear in
// gives them the ids that `docx.rs` writes.
function withPlainIds(parts: Record<string, string>): Record<string, string> {
  const found = parts["word/document.xml"].matchAll(
    /r:(?:id|embed)="([^"]+)"/g,
  );
  const ids = [...new Set([...found].map((match) => match[1]))];
  const plain = (text: string) =>
    ids.reduce(
      (all, id, index) => all.replaceAll(`"${id}"`, `"rIdLink${index + 1}"`),
      text,
    );
  return Object.fromEntries(
    Object.entries(parts).map(([name, text]) => [name, plain(text)]),
  );
}

async function docxParts(resume: Resume): Promise<Record<string, string>> {
  const document = buildAwalDocx(resumeToPreview(resume));
  const zip = await JSZip.loadAsync(await Packer.toBuffer(document));
  const names = Object.keys(zip.files).filter(
    (name) => !zip.files[name].dir && !name.startsWith("word/media/"),
  );
  const texts = await Promise.all(
    names.map(async (name) => [name, await zip.files[name].async("string")]),
  );
  return withPlainIds(Object.fromEntries(texts));
}

const MADE_AT = /\d{4}-\d\d-\d\dT[\d:.]+Z/g;
const RELS = "word/_rels/document.xml.rels";
const BODY = /(?<=<w:body>).*(?=<w:sectPr>)/s;

const NUMBERING = "word/numbering.xml";
/** What a file defines beside Word's own dots, which are number 1. */
const MADE_LISTS =
  /<w:(abstractNum|num) w:(?:abstractNumId|numId)="(?!1")\d+".*?<\/w:\1>/gs;

/** What is the same in every file: the body, its links, and its lists differ. */
function sharedParts(parts: Record<string, string>): ReadonlyArray<string[]> {
  const { [RELS]: _, ...rest } = parts;
  return Object.entries({
    ...rest,
    [NUMBERING]: rest[NUMBERING].replace(MADE_LISTS, ""),
    "word/document.xml": rest["word/document.xml"].replace(BODY, "{body}"),
    "docProps/core.xml": rest["docProps/core.xml"].replaceAll(MADE_AT, "{now}"),
  });
}

const DOCX_CASES = [
  ...CASES,
  ["photo", withPhoto(HARD_RESUME)] as const,
  ["blank", createEmptyResume("")],
] as ReadonlyArray<readonly [string, Resume]>;
const DOCX = await Promise.all(
  DOCX_CASES.map(async ([name, resume]) => {
    const parts = await docxParts(resume);
    return { name, resume, parts, shared: JSON.stringify(sharedParts(parts)) };
  }),
);
if (new Set(DOCX.map((item) => item.shared)).size !== 1) {
  throw new Error("a part that every .docx shared now differs");
}
writeFileSync(
  join(CORE, "assets/docx-parts.txt"),
  JSON.parse(DOCX[0].shared)
    .map((part: string[]) => `${JSON.stringify(part)}\n`)
    .join(""),
);
writeLines(
  "docx",
  DOCX.map((item) => {
    const body = item.parts["word/document.xml"].match(BODY)?.[0] ?? "";
    const rels = item.parts[RELS].replace(/media\/\w+\./, "media/photo.");
    return {
      name: item.name,
      body: kept("docx", `${item.name}.xml`, body),
      rels: kept("docx", `${item.name}.rels`, rels),
      lists: kept("docx", `${item.name}.lists`, item.parts[NUMBERING]),
    };
  }),
);

// --- YAML -------------------------------------------------------------------

writeLines(
  "yaml-resumes",
  CASES.map(([name, resume]) => ({
    name,
    hash: kept("yaml", `${name}.yaml`, resumeToYaml(resume)),
  })),
);

const PIECES = [
  ..." \n\t'\"#:-?!&*|>%@`,[]{}a0.\\~",
  "\n\n",
  "  ",
  "- ",
  ": ",
  "---",
  "...",
  "true",
  "null",
  "word",
  "é",
  "🎉",
  "\u0000",
  "\u0085",
  "\u00a0",
  "\u2028",
  "\u001b",
  "\r",
];
const random = createRandom(7);
const STRINGS = [
  "",
  ...["1", "-1.5", "1e3", "0x1F", "0o7", ".5", "5.", "+1", "1_000", "012", "."],
  ...[
    "yes",
    "True",
    "NULL",
    "~",
    ".inf",
    "-.INF",
    ".NaN",
    "+.nan",
    "2020-01-01",
  ],
  "a line that is much longer than forty characters\nand one more \n line\n",
  "a long one with a control \u0007 character\n\n\nand  \n more lines \n",
  ...Array.from({ length: 1500 }, () =>
    Array.from(
      { length: 1 + random(8) },
      () => PIECES[random(PIECES.length)],
    ).join(""),
  ),
];
const YAML_OPTIONS = { lineWidth: 0, blockQuote: "literal" } as const;
writeLines(
  "yaml-strings",
  STRINGS.map((text) => ({
    text,
    yaml: YAML.stringify({ a: text, b: [{ c: text }] }, YAML_OPTIONS),
  })),
);

const YAML_TEXTS = [
  "",
  "# only a comment\n",
  "---\n",
  "a: 1\n...\n",
  "---\na: 1\n---\nb: 2\n",
  "%YAML 1.2\n---\na: yes\n",
  "\ufeffa: 1\n",
  "a: 1\r\nb: [x, 'y', \"z\\n\\x41\\u00e9\"]\r\n",
  "a: 1\na: 2\n",
  "1: a\n'1': b\n~: c\ntrue: d\n1.50: e\n",
  "? a\n: b\n? c\n",
  "a: &x {b: 1}\nc: *x\nd: *x\n",
  "a: *nope\n",
  "<<: {a: 1}\nb: 2\n",
  "a: !!str 5\nb: !!int '5'\nc: !!float 5\nd: !foo bar\ne: !!bool x\nf: ! 7\n",
  "a: 0o17\nb: 0x1f\nc: 012\nd: +15550101234\ne: 6281234567890123456\nf: 1e3\ng: -0\nh: .5\ni: 5.\nj: 1.50\nk: -.5e-3\n",
  "a: yes\nb: No\nc: 2020-01-01\nd: 12:30\ne: 1_000\nf: 0b1\ng: NULL\nh: ~\ni:\nj: TRUE\n",
  "a: |\n  one\n   two\n\n  three\n\nb: >\n  one\n  two\n\n  three\n",
  "a: |-\n  x\n\n\nb: |+\n  x\n\nc: >-\n  a\n   b\n  c\n",
  "a: |2\n    x\n   y\n",
  "a: one\n  two\n\n  three\n",
  "a: 'it''s'\nb: \"a\n  b\"\n",
  "a:\n- 1\n- - 2\n  - 3\n- b: 1\n  c: 2\n",
  "a: {b: 1, c, d: [e, {f: g}], 'h':1}\n",
  "a: b: c\n",
  "a:\n\t- b\n",
  "a: 'open\n",
  "a: [1, 2\n",
  "a: {b: 1\n",
  " a: 1\nb: 2\n",
  "a: 1\n  b: 2\n",
  "a: @x\n",
  "a: `x`\n",
  "a: %x\n",
  "- a\nb: 1\n",
  "just text\n",
  "[1, 2, 3]\n",
  'a: "\\q"\n',
  "a: 1 # note\nb: x#y\nc: 'x' # y\n",
  "a: x: y\n",
  "a:b\n",
  "a: -\n",
  "a: - b\n",
  "a: ? b\n",
  "a: 1\n\n\n# end",
  "{a: 1}\n{b: 2}\n",
  'a: "x" y\n',
  "\"a\": 1\n'b' : 2\n",
  "a: https://x.dev/a#b\nb: x, y\nc: [https://x.dev]\n",
];
const jsonOf = (text: string): string | null => {
  try {
    return JSON.stringify(YAML.parse(text, { logLevel: "error" }) ?? null);
  } catch {
    return null;
  }
};
writeLines(
  "yaml-reads",
  YAML_TEXTS.map((text) => ({ text, json: jsonOf(text) })),
);

// --- The code mode ----------------------------------------------------------

const withoutPhoto = (resume: Resume): Resume => ({
  ...resume,
  header: { ...resume.header, photo: undefined },
});
/** What an edit gives: the ids it kept, and the whole résumé as text. */
async function editOf(resume: Resume, text: string, format: CodeFormat) {
  const edit = await applyCodeText({ resume, text, format });
  if (!edit.parsed.ok) return { error: edit.parsed.kind };
  const next = edit.resume;
  if (next === resume) return { same: true, ignored: edit.ignored };
  const known = new Set([
    ...(resume.header.links ?? []).map((link) => link.id),
    ...resume.sections.flatMap((section) => [
      section.id,
      ...section.entries.map((entry) => entry.id),
    ]),
  ]);
  const idOf = (item: { id: string }) => (known.has(item.id) ? item.id : "new");
  return {
    ignored: edit.ignored,
    photo: next.header.photo === resume.header.photo,
    ids: [
      (next.header.links ?? []).map(idOf).join(" "),
      ...next.sections.map((section) =>
        [idOf(section), ...section.entries.map(idOf)].join(" "),
      ),
    ],
    yaml: resumeToYaml(withoutPhoto(next)),
  };
}

writeLines(
  "code-text",
  await Promise.all(
    CASES.map(async ([name, resume]) => {
      const text = resumeToCodeText(resume, "markdown");
      return {
        name,
        markdown: kept("markdown", `${name}.md`, text),
        yaml: hashOf(resumeToCodeText(resume, "yaml")),
        json: hashOf(resumeToCodeText(resume, "json")),
        same: (await editOf(resume, text, "markdown")).same ?? false,
      };
    }),
  ),
);

const MD_PIECES = [
  ..." \n*_[]()<>\\#-+1.):&\t`~!|{}aé的%。",
  "\n\n",
  "\n  ",
  "\n    ",
  "**",
  "***",
  "- ",
  "\n- ",
  "\n1. ",
  "\n2) ",
  "\n* ",
  "\n# ",
  "\n## ",
  "\n### ",
  "\n#### ",
  "\n### -\n",
  "[a](b.co)",
  "](",
  "](<",
  "](https://a.co/x_(y) 'title')",
  "](javascript:x)",
  "](a&amp;b&#65;)",
  "Company: Acme\n",
  "\nDates: 2020 – 2021\n",
  "Role: x\n",
  "Email: a@b.co\n",
  "\nGitHub: github.com/a\n",
  "\nWebsite: a.co\n",
  "\nLevel: Expert\n",
  "\n## Experience\n",
  "\n## Skills\n",
  "\n## Compétences\n",
  "\n## Notes {variant=list}\n",
  "\n## Work {type=experience}\n",
  "\n## Awards\n",
  "\n## Certifications\n",
  "\n## Summary\n",
  "\n## Education\n",
  "  \n",
  "\\\n",
  "word",
  "two words",
  "🎉",
  "\r\n",
  "\u00a0",
  "\u3000",
  "日本",
  "“",
];
const HARD_MD = resumeToCodeText(HARD_RESUME, "markdown");
const pickMd = () => MD_PIECES[random(MD_PIECES.length)];
const MD_TEXTS = [
  "",
  "\n",
  "text",
  "# Ann",
  "# A B C\nLast name: Z",
  "a **85%**的 b*。*c 的**“x”**y __的__",
  "## Skills\n\nGo\nRust: Expert\n\n- - deep: x\n  - y\n\n### A: B\nProficiency: Low\nrest\n\nmore\n\n#### x\n",
  "## Experience\n\n### x\n\nCompany: a\nnot a label\nLocation: b\n\n1. a\n\n   b\n2. c\n",
  `## ${"x".repeat(50)}: y\n\n${"y".repeat(41)}: z`,
  "## Skills\n\n- a\n\n## Skills\n\n- b\n",
  `${"*a ".repeat(120)}${"b* ".repeat(120)}`,
  `${"- ".repeat(80)}deep`,
  ...Array.from({ length: 900 }, () =>
    Array.from({ length: 2 + random(24) }, pickMd).join(""),
  ),
  ...Array.from({ length: 300 }, () => {
    const at = random(HARD_MD.length);
    return HARD_MD.slice(0, at) + pickMd() + HARD_MD.slice(at + random(12));
  }),
].map((text) => text.toWellFormed());
writeLines(
  "code-edits",
  await Promise.all([
    ...MD_TEXTS.map(async (text) => {
      const { yaml, ...edit } = await editOf(HARD_RESUME, text, "markdown");
      const hash = yaml && hashOf(yaml);
      return { format: "markdown", text, ...edit, hash, yaml: OUT && yaml };
    }),
    ...(["yaml", "json"] as const).flatMap((format) => {
      const text = resumeToCodeText(HARD_RESUME, format);
      return [
        text,
        text.replace("Hard", "Soft"),
        text.replace(/"?lineHeight.*\n/, ""),
        text
          .replace(/"?template"?:.*\n/, "")
          .replace(/ *"?language"?:.*\n/, ""),
        text.replace("- platform: website", "- platform: gitlab"),
        text.replace(/"?type"?: "?skills"?/, "type: nope"),
        format === "json" ? "{" : "a: [",
      ].map(async (text) => {
        const { yaml, ...edit } = await editOf(HARD_RESUME, text, format);
        const hash = yaml && hashOf(yaml);
        return { format, text, ...edit, hash, yaml: OUT && yaml };
      });
    }),
  ]),
);
