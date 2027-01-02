/**
 * Writes the samples, icons, and test fixtures of the desktop app from the web
 * code, so the Rust tests compare against what the web app really does.
 * Run from the repository root, after an install:
 * `bun apps/desktop/scripts/generate-fixtures.ts && pnpm biome check --write apps/desktop`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { createApplication } from "../../../packages/resume/src/application";
import { profileBackupToJson } from "../../../packages/resume/src/backup/profile-backup";
import { convertCustomSection } from "../../../packages/resume/src/custom-section";
import { FIELD_SAMPLES } from "../../../packages/resume/src/field-samples";
import {
  isLinkUnusable,
  isOffPrefix,
  LINK_PLATFORMS,
  linkFromHandle,
  linkHandle,
  linkPrefix,
  switchLinkPlatform,
} from "../../../packages/resume/src/header-links";
import { resumeToJson } from "../../../packages/resume/src/interchange/json";
import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "../../../packages/resume/src/interchange/markdown";
import { validateInterchange } from "../../../packages/resume/src/interchange/validate";
import { createLetter } from "../../../packages/resume/src/letter/create-letter";
import { runMigrations } from "../../../packages/resume/src/migrations";
import { createProfile } from "../../../packages/resume/src/profile";
import { measureReadiness } from "../../../packages/resume/src/readiness";
import { SAMPLE_RESUMES } from "../../../packages/resume/src/samples";
import { SECTION_ORDER_PRESETS } from "../../../packages/resume/src/schema-registry";
import {
  presetColors,
  TEMPLATE_PRESETS,
} from "../../../packages/resume/src/template-presets";
import {
  SORTED_TEMPLATES,
  TEMPLATE_FONT_SLOTS,
  TEMPLATE_LINE_HEIGHT,
  templateHasContactIcons,
} from "../../../packages/resume/src/templates";
import type { Resume } from "../../../packages/resume/src/types";
import { resumeToPreview } from "../../web/src/components/editor/resume-to-preview";
import { resumeToText } from "../../web/src/components/editor/resume-to-text";
import { LINK_PLATFORM_ICONS } from "../../web/src/components/shared/link-platform-icons";
import { HARD_RESUME } from "./hard-resume";

const CORE = join(import.meta.dirname, "../crates/core");
const SAMPLES = join(CORE, "assets/samples");
const ICONS = join(CORE, "assets/icons");
const FIXTURES = join(CORE, "tests/fixtures");

const webRequire = createRequire(
  join(import.meta.dirname, "../../web/package.json"),
);
const { createElement } = webRequire("react");
const { renderToStaticMarkup } = webRequire("react-dom/server");
const { R } = webRequire("@mobily/ts-belt");
const { EnvelopeSimpleIcon, LinkIcon, MapPinIcon, PhoneIcon } = webRequire(
  "@phosphor-icons/react",
);

for (const folder of [SAMPLES, ICONS, FIXTURES]) {
  mkdirSync(folder, { recursive: true });
}

function writeJson(path: string, value: unknown): void {
  writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
}

// The exports are compared byte for byte, so they end in `.txt`: Biome would
// format a `.json` file.
function writeCase(name: string, resume: Resume): void {
  writeFileSync(
    join(FIXTURES, `${name}.interchange.txt`),
    resumeToJson(resume),
  );
  writeFileSync(
    join(FIXTURES, `${name}.export.txt`),
    resumeToText(resumeToPreview(resume)),
  );
}

for (const [language, resume] of Object.entries(SAMPLE_RESUMES)) {
  writeJson(join(SAMPLES, `${language}.json`), resume);
  writeCase(language, resume);
}
writeJson(join(FIXTURES, "hard.json"), HARD_RESUME);
writeCase("hard", HARD_RESUME);

// Every sample person by field of work and language, one line, because the
// readiness check reads them all. It ends in `.txt` to stay as it is.
writeFileSync(
  join(SAMPLES, "fields.txt"),
  `${JSON.stringify(FIELD_SAMPLES)}\n`,
);

const own = (resume: Resume, fields: Record<string, string>): Resume => ({
  ...resume,
  header: {
    ...resume.header,
    fields: {
      ...resume.header.fields,
      ...Object.fromEntries(
        Object.entries(fields).map(([key, value]) => [
          key,
          { kind: "plain" as const, value },
        ]),
      ),
    },
  },
});
const READINESS: ReadonlyArray<Resume> = [
  SAMPLE_RESUMES.en,
  SAMPLE_RESUMES.zh,
  HARD_RESUME,
  own(SAMPLE_RESUMES.en, { firstName: "Ana" }),
  own(SAMPLE_RESUMES.en, { firstName: "Ana", email: "ana@site.dev" }),
  {
    ...SAMPLE_RESUMES.en,
    contactLabels: { email: "Email" },
    sections: SAMPLE_RESUMES.en.sections.map((section) => ({
      ...section,
      hidden: section.type === "skills",
    })),
  },
];
writeJson(
  join(FIXTURES, "readiness.json"),
  READINESS.map((resume) => {
    const { percent, checks } = measureReadiness(resume);
    return {
      resume,
      percent,
      checks: checks.map((check) => ({ id: check.id, done: check.done })),
    };
  }),
);

const icons = {
  ...LINK_PLATFORM_ICONS,
  phone: PhoneIcon,
  email: EnvelopeSimpleIcon,
  link: LinkIcon,
  location: MapPinIcon,
};
for (const [name, icon] of Object.entries(icons)) {
  const svg = renderToStaticMarkup(createElement(icon, { color: "#000" }));
  writeFileSync(join(ICONS, `${name}.svg`), `${svg}\n`);
}

const MARKDOWN = [
  "",
  "plain",
  "**bold** and *italic* and ***both***",
  "**bold *nested* bold**",
  "*italic **nested** italic*",
  "[link](example.com) then [bad](javascript:alert) then [mail](mailto:a@b.c)",
  "[**bold link**](https://a.b/c\\)d)",
  "a \\* star, \\[brackets\\], \\\\ slash, 2 * 3",
  "open **never closed and *this too",
  "- one\n- two **b**\n\npara\n\n1. first\n2) second\n- third",
  "* star bullet\n+ not a bullet",
  "\\- not a list",
  "1\\. not a list",
  "  - indented\n\t- tabbed",
  "-no space",
  "line one\nline two\r\nline three",
  "- \n- filled\n-  ",
  "**a****b**",
  "****",
  "** spaced **",
  "[text](unclosed",
  "[a](b) [c]",
  "ümlaut **日本語** émoji 🎉 *ok*",
  "[](https://empty.example)",
  "trailing backslash \\",
  "\\q unknown escape \\!",
];
writeJson(
  join(FIXTURES, "markdown.json"),
  MARKDOWN.map((markdown) => {
    const doc = markdownToTiptap(markdown);
    return { markdown, doc, back: tiptapToMarkdown(doc) };
  }),
);

const ADDRESSES = [
  "",
  "jane",
  "jane.dev",
  "https://www.github.com/jane",
  "linkedin.com/in/jane",
  "https://linkedin.com/company/acme",
  "http://localhost:3000",
  "youtu.be/abc",
  "Medium.com/@jane",
  "not an address",
];
const PLATFORM_IDS = LINK_PLATFORMS.map((platform) => platform.id);
writeJson(join(FIXTURES, "links.json"), {
  prefixes: Object.fromEntries(
    PLATFORM_IDS.map((id) => [id, linkPrefix(id) ?? null]),
  ),
  cases: PLATFORM_IDS.flatMap((platform) =>
    ADDRESSES.map((url) => {
      const link = { id: "x", platform, url };
      return {
        platform,
        url,
        handle: linkHandle(platform, url),
        offPrefix: isOffPrefix(platform, url),
        fromHandle: linkFromHandle(platform, url),
        unusable: isLinkUnusable(link),
        switched: Object.fromEntries(
          ["website", "github", "medium", "substack"].map((next) => [
            next,
            switchLinkPlatform(
              link,
              next as (typeof PLATFORM_IDS)[number],
              undefined,
            ).url,
          ]),
        ),
      };
    }),
  ),
});

const CUSTOM = HARD_RESUME.sections.filter(
  (section) => section.type === "custom",
);
writeJson(join(FIXTURES, "sections.json"), {
  orders: SECTION_ORDER_PRESETS,
  custom: CUSTOM.map((section) => ({
    section,
    list: convertCustomSection(section, "list").entries.map((e) => e.fields),
    rich: convertCustomSection(section, "rich").entries.map((e) => e.fields),
  })),
});

writeJson(join(FIXTURES, "templates.json"), {
  templates: SORTED_TEMPLATES.map((template) => ({
    id: template.id,
    name: template.name,
    lineHeight: TEMPLATE_LINE_HEIGHT[template.id],
    icons: templateHasContactIcons(template.id),
    ...TEMPLATE_FONT_SLOTS[template.id],
  })),
  presets: TEMPLATE_PRESETS.map((preset) => ({
    id: preset.id,
    field: preset.field,
    layout: preset.layout,
    font: preset.font ?? null,
    colors: presetColors(preset) ?? null,
  })),
});

const base = { format: "lanjut-resume", version: 1 };
const INVALID: ReadonlyArray<unknown> = [
  { ...base, version: 2 },
  { ...base, titel: "typo" },
  { ...base, language: "xx" },
  { ...base, sectionSpacing: 1.5 },
  { ...base, sectionSpacing: 61 },
  { ...base, letterSpacing: 0.6 },
  { ...base, lineHeight: "1.4" },
  { ...base, colors: { name: "#ffffff" } },
  { ...base, colors: { rule: "red" } },
  { ...base, contactLabels: { email: "  " } },
  { ...base, header: { nickname: "x" } },
  { ...base, header: { links: [{ platform: "myspace", url: "x" }] } },
  {
    ...base,
    header: {
      links: Array.from({ length: 6 }, () => ({ platform: "x", url: "x.com" })),
    },
  },
  { ...base, photo: "data:image/gif;base64,AAAA" },
  { ...base, photoAlign: "left" },
  { ...base, sections: [{ type: "hobbies" }] },
  { ...base, sections: [{ type: "skills", columns: 3 }] },
  { ...base, sections: [{ type: "skills" }, { type: "skills" }] },
  { ...base, sections: [{ type: "summary", entries: [] }] },
  { ...base, sections: [{ type: "custom", entries: [] }] },
  { ...base, sections: [{ type: "custom", variant: "list", body: "x" }] },
  { ...base, sections: [{ type: "projects", entries: [{ location: "x" }] }] },
  { ...base, sections: [{ type: "education", entries: [{ degree: true }] }] },
];
writeJson(
  join(FIXTURES, "invalid.json"),
  INVALID.map((document) => {
    const result = validateInterchange(document);
    if (result.ok || result.kind !== "schema") {
      throw new Error(`expected a schema error: ${JSON.stringify(document)}`);
    }
    return { document, paths: result.issues.map((issue) => issue.path) };
  }),
);

const WHEN = "2026-05-01T08:00:00.000Z";
const profile = {
  ...createProfile("John", "profile-one"),
  createdAt: WHEN,
  updatedAt: WHEN,
  header: HARD_RESUME.header,
  summary: markdownToTiptap("Profile **summary**"),
};
const second = {
  ...createProfile("Second", "profile-two"),
  createdAt: WHEN,
  updatedAt: WHEN,
};
const application = {
  ...createApplication("profile-one"),
  id: "application-one",
  company: "Acme",
  role: "Engineer",
  resumeId: HARD_RESUME.id,
  letterId: "letter-one",
  postingText: "We need Rust.",
  createdAt: WHEN,
  updatedAt: WHEN,
};
const letter = {
  ...createLetter({
    resumeId: HARD_RESUME.id,
    date: "2026-05-01",
    application,
  }),
  id: "letter-one",
  body: markdownToTiptap("Dear **Acme**,\n\n- one\n- two"),
  createdAt: WHEN,
  updatedAt: WHEN,
};
const backup = JSON.parse(
  profileBackupToJson(
    [
      {
        profile,
        resumes: [HARD_RESUME, SAMPLE_RESUMES.id],
        letters: [letter],
        applications: [application],
      },
      { profile: second, resumes: [], letters: [], applications: [] },
    ],
    WHEN,
  ),
);
writeJson(join(FIXTURES, "backup-v4.json"), backup);
const v3Profiles = backup.profiles.map(
  (item: { resumes: ReadonlyArray<object>; applications: object[] }) => ({
    ...item,
    resumes: item.resumes.map((resume) => ({ ...resume, letters: undefined })),
    applications: item.applications.map((job) => ({
      ...job,
      letterId: undefined,
    })),
  }),
);
writeJson(join(FIXTURES, "backup-v3.json"), {
  ...backup,
  version: 3,
  profiles: v3Profiles,
});
const v2Profiles = v3Profiles.map((item: { applications?: unknown }) => ({
  ...item,
  applications: undefined,
}));
writeJson(join(FIXTURES, "backup-v2.json"), {
  ...backup,
  version: 2,
  profiles: v2Profiles,
});
const { resumes, ...onlyProfile } = v2Profiles[0];
writeJson(join(FIXTURES, "backup-v1.json"), {
  format: backup.format,
  version: 1,
  exportedAt: backup.exportedAt,
  profile: onlyProfile,
  photos: backup.photos,
  resumes,
});

// The documents of the desktop versions before this one, and what the web makes
// of them. The links get random ids, so their places stand in for them.
const plain = (value: string) => ({ kind: "plain", value });
const OLD_LINKS = {
  website: plain("https://ada.example"),
  linkedin: plain("linkedin.com/in/ada"),
  link: plain("github.com/ada"),
};

function atVersion(schemaVersion: number, fields: Record<string, unknown>) {
  const { links: _links, ...header } = HARD_RESUME.header;
  const sections = HARD_RESUME.sections.map((section) => ({
    ...section,
    entries: section.entries.map((entry) => {
      const { companyContext, ...rest } = entry.fields;
      const isOld = schemaVersion < 24 || companyContext === undefined;
      return { ...entry, fields: isOld ? rest : entry.fields };
    }),
  }));
  return {
    ...HARD_RESUME,
    schemaVersion,
    header: { ...header, fields: { ...header.fields, ...fields } },
    sections,
    contactLabels:
      schemaVersion < 27
        ? undefined
        : { email: "Mail", website: "My site", link: "Code", gone: "Gone" },
  };
}

const oldCases = [
  ...[23, 24, 25, 26, 27].map((version) => ({
    name: `version ${version}`,
    before: atVersion(version, OLD_LINKS),
  })),
  {
    name: "empty addresses",
    before: atVersion(27, { website: plain(" "), linkedin: plain("") }),
  },
  { name: "no old address", before: atVersion(27, {}) },
  {
    name: "a header of another shape",
    before: { ...atVersion(27, {}), header: { fields: [] } },
  },
  {
    name: "parts of another shape",
    before: {
      schemaVersion: 23,
      sections: [
        null,
        { type: "experience", entries: [null, { id: "a" }, { fields: {} }] },
        { type: "internship", entries: "none" },
        { type: "skills", entries: [{ fields: {} }] },
      ],
    },
  },
  { name: "the newest version", before: HARD_RESUME },
].map((one) => {
  const before = JSON.parse(JSON.stringify(one.before));
  const after = R.toNullable(runMigrations(before));
  const links = before.schemaVersion < 28 ? (after?.header?.links ?? []) : [];
  const text = links.reduce(
    (all: string, link: { readonly id: string }, at: number) =>
      all.replaceAll(link.id, `link-${at}`),
    JSON.stringify(after),
  );
  return { ...one, before, after: JSON.parse(text) };
});
mkdirSync(join(FIXTURES, "older"), { recursive: true });
writeFileSync(
  join(FIXTURES, "older/steps.txt"),
  `${oldCases.map((one) => JSON.stringify(one)).join("\n")}\n`,
);
