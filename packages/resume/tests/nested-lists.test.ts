import { A, R } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import {
  parseProfileBackup,
  profileBackupToJson,
} from "../src/backup/profile-backup";
import {
  applyCodeText,
  type CodeFormat,
  resumeToCodeText,
} from "../src/interchange/code-edit";
import {
  importResumeFromJson,
  importResumeFromYaml,
} from "../src/interchange/import-file";
import { resumeToJson } from "../src/interchange/json";
import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "../src/interchange/markdown";
import { resumeToYaml } from "../src/interchange/yaml";
import { createLetter } from "../src/letter/create-letter";
import { createProfile } from "../src/profile";
import { tiptapToRichBlocks } from "../src/rich-content";
import { richBlocksToText } from "../src/rich-rows";
import { SEED_RESUME } from "../src/seed";
import type { Resume } from "../src/types";

const OPTIONS = {
  title: "Copy",
  templateId: SEED_RESUME.templateId,
  language: SEED_RESUME.language,
};
const AT = "2027-01-01T08:00:00.000Z";

const words = (text: string): JSONContent => ({
  type: "paragraph",
  content: [{ type: "text", text }],
});
const item = (text: string, ...inside: JSONContent[]): JSONContent => ({
  type: "listItem",
  content: [words(text), ...inside],
});
const dots = (...content: JSONContent[]): JSONContent => ({
  type: "bulletList",
  content,
});
const numbers = (...content: JSONContent[]): JSONContent => ({
  type: "orderedList",
  content,
});
const doc = (...content: JSONContent[]): JSONContent => ({
  type: "doc",
  content,
});

const CASES: ReadonlyArray<readonly [name: string, value: JSONContent]> = [
  ["one level", doc(dots(item("Paint"), item("Ropes")), numbers(item("Gate")))],
  [
    "three levels",
    doc(
      dots(
        item("Paint", dots(item("Blue paint", dots(item("Dark blue paint"))))),
        item("Ropes"),
      ),
    ),
  ],
  [
    "dots in numbers",
    doc(
      numbers(
        item("Open the gate", dots(item("Lift the latch"))),
        item("Close the gate"),
      ),
    ),
  ],
  [
    "numbers in dots",
    doc(
      dots(item("Gate", numbers(item("Lift"), item("Push"))), item("Harbour")),
    ),
  ],
];

/** The seed with one description that holds the case. */
function resumeWith(value: JSONContent): Resume {
  return {
    ...SEED_RESUME,
    sections: A.map(SEED_RESUME.sections, (section) => {
      if (section.type !== "summary") return section;
      return {
        ...section,
        entries: A.map(section.entries, (entry) => ({
          ...entry,
          fields: { ...entry.fields, body: { kind: "richtext", value } },
        })),
      };
    }) as Resume["sections"],
  };
}

function summaryOf(resume: Resume): JSONContent | undefined {
  const section = resume.sections.find((one) => one.type === "summary");
  const field = section?.entries[0]?.fields.body;
  return field?.kind === "richtext" ? field.value : undefined;
}

function imported(result: ReturnType<typeof importResumeFromJson>): Resume {
  if (!result.ok) throw new Error("The file does not read.");
  return result.resume;
}

/** Changes the employer in the code view, and gives the summary after it. */
async function editInCode(resume: Resume, format: CodeFormat) {
  const text = resumeToCodeText(resume, format).replace("Acme Corp", "Acme");
  const edit = await applyCodeText({ resume, text, format });
  return summaryOf(edit.resume);
}

describe.each(CASES)("a list with %s", (_name, value) => {
  const resume = resumeWith(value);
  const profile = {
    ...createProfile("Work", "p-1"),
    createdAt: AT,
    updatedAt: AT,
  };

  it("keeps the words of each item apart", () => {
    const text = richBlocksToText(tiptapToRichBlocks(value)).join("\n");
    expect(text).not.toMatch(/[a-z][A-Z]/);
  });

  it("reads back from the text of a field", () => {
    expect(markdownToTiptap(tiptapToMarkdown(value))).toEqual(value);
  });

  it("reads back from a JSON file", () => {
    const read = imported(importResumeFromJson(resumeToJson(resume), OPTIONS));
    expect(summaryOf(read)).toEqual(value);
  });

  it("reads back from a YAML file", () => {
    const read = imported(importResumeFromYaml(resumeToYaml(resume), OPTIONS));
    expect(summaryOf(read)).toEqual(value);
  });

  it.each(["markdown", "yaml", "json"] as const)(
    "stays after an edit of another field in the %s code",
    async (format) => {
      expect(await editInCode(resume, format)).toEqual(value);
    },
  );

  it("reads back from a profile backup", () => {
    const letter = {
      ...createLetter({ resumeId: resume.id, date: "2027-01-01" }),
      body: value,
    };
    const file = profileBackupToJson(
      [
        {
          profile: { ...profile, summary: value },
          resumes: [resume],
          letters: [letter],
          applications: [],
        },
      ],
      AT,
    );
    const read = A.getUnsafe(R.getExn(parseProfileBackup(file)), 0);
    expect({
      profile: read.profile.summary,
      resume: read.resumes[0] && summaryOf(read.resumes[0]),
      letter: read.letters[0]?.body,
    }).toEqual({ profile: value, resume: value, letter: value });
  });
});
