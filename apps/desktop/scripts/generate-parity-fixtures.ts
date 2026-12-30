/**
 * Writes the fixtures of the tracker, the exports, the interchange texts, the
 * code mode, and the PDF import from the web code. The large outputs are kept
 * as hashes. Set `PARITY_OUT` to a folder to also get each one whole.
 * Run from the repository root, after an install:
 * `bun apps/desktop/scripts/generate-parity-fixtures.ts`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import {
  type Application,
  createApplication,
  withStage,
} from "../../../packages/resume/src/application";
import {
  type ProfileBackup,
  profileBackupToJson,
} from "../../../packages/resume/src/backup/profile-backup";
import { planBackupImport } from "../../../packages/resume/src/backup/profile-import-plan";
import { createEmptyResume } from "../../../packages/resume/src/factory";
import { FIELD_SAMPLES } from "../../../packages/resume/src/field-samples";
import { resumeToYaml } from "../../../packages/resume/src/interchange/yaml";
import { matchPosting } from "../../../packages/resume/src/match";
import { MATCH_STOP_WORDS } from "../../../packages/resume/src/match-stop-words";
import { createProfile } from "../../../packages/resume/src/profile";
import { SAMPLE_RESUMES } from "../../../packages/resume/src/samples";
import type { Resume } from "../../../packages/resume/src/types";
import { buildAwalDocx } from "../../web/src/components/editor/docx/resume-to-docx";
import { resumeToPreview } from "../../web/src/components/editor/resume-to-preview";
import { resumeToText } from "../../web/src/components/editor/resume-to-text";
import { HARD_RESUME } from "./hard-resume";

const webRequire = createRequire(
  join(import.meta.dirname, "../../web/package.json"),
);
const { Packer } = webRequire("docx");
const JSZip = webRequire("jszip");
const YAML = createRequire(
  join(import.meta.dirname, "../../../packages/resume/package.json"),
)("yaml");

const CORE = join(import.meta.dirname, "../crates/core");
const PARITY = join(CORE, "tests/fixtures/parity");
const OUT = process.env.PARITY_OUT;
mkdirSync(PARITY, { recursive: true });

/** One value to a line, in a `.txt` file that Biome leaves alone. */
export function writeLines(name: string, values: ReadonlyArray<unknown>): void {
  const lines = values.map((value) => `${JSON.stringify(value)}\n`);
  writeFileSync(join(PARITY, `${name}.txt`), lines.join(""));
}

/** FNV-1a over the UTF-8 bytes, as `tests/common` counts it. */
export function hashOf(text: string): string {
  const mask = (1n << 64n) - 1n;
  let hash = 0xcbf29ce484222325n;
  for (const byte of new TextEncoder().encode(text)) {
    hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & mask;
  }
  return hash.toString(16).padStart(16, "0");
}

/** The hash for the fixture, and the text itself for a person who debugs. */
export function kept(folder: string, name: string, text: string): string {
  if (OUT) {
    mkdirSync(join(OUT, folder), { recursive: true });
    writeFileSync(join(OUT, folder, name), text);
  }
  return hashOf(text);
}

/** Every résumé that the tests read, by the name that they give it. */
export const CASES: ReadonlyArray<readonly [string, Resume]> = [
  ...Object.entries(SAMPLE_RESUMES),
  ["hard", HARD_RESUME] as const,
  ...Object.entries(FIELD_SAMPLES).flatMap(([field, people]) =>
    Object.entries(people).map(
      ([language, resume]) => [`${field}.${language}`, resume] as const,
    ),
  ),
];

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
  postingUrl: "https://jobs.example.com/platform",
  postingText: "Go, Kubernetes\nOn-call.\u2028\u0001\u007f",
  notes: "Referral\tnote",
  revision: 4,
});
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
    applications: [
      withStage(job("a-1", "p-work"), "interview", LATER),
      job("a-2", "p-work"),
      { ...dated(createApplication("p-work", "a-3")), stage: "rejected" },
    ],
  },
  {
    profile: dated(createProfile("Freelance", "p-fr")),
    resumes: [],
    applications: [],
  },
] as ReadonlyArray<ProfileBackup>;
const stored = (resume: Resume) => ({ ...resume, profileId: "p-work" });
const LOCALS = [
  { profiles: [], resumes: [], applications: [] },
  {
    profiles: [person],
    resumes: [
      { id: "r-en", updatedAt: AT },
      { id: "r-zh", updatedAt: "2025-01-01T00:00:00.000Z" },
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
    applications: [],
  },
  {
    profiles: [{ ...person, name: "Old", updatedAt: "2025-01-01T00:00:00Z" }],
    resumes: [],
    applications: [],
  },
];
writeLines("backup-write", [
  {
    backups: BACKUPS.map((backup) => ({
      ...backup,
      resumes: backup.resumes.map(stored),
    })),
    at: LATER,
    file: profileBackupToJson(BACKUPS, LATER),
    plans: LOCALS.map((local) => ({
      local,
      plans: planBackupImport(BACKUPS, local).map((plan) => ({
        action: plan.profileAction,
        add: plan.add.map((item) => item.id),
        update: plan.update.map((item) => item.id),
        keep: plan.keep,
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

/** What is the same in every file: only the body and its links differ. */
function sharedParts(parts: Record<string, string>): ReadonlyArray<string[]> {
  const { [RELS]: _, ...rest } = parts;
  return Object.entries({
    ...rest,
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

/** The same numbers on each run, so the fixtures do not change by themselves. */
export function createRandom(seed: number): (below: number) => number {
  let state = seed;
  return (below) => {
    state = (Math.imul(state, 1103515245) + 12345) & 0x7fffffff;
    return Math.floor((state / 0x80000000) * below);
  };
}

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
