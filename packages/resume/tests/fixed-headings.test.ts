import { A, D, O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { createCustomSection, createEmptySection } from "../src/factory";
import { parseResumeText } from "../src/import/parse";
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
import { typeOfTitle } from "../src/interchange/resume-md-schema";
import { resumeToYaml } from "../src/interchange/yaml";
import { coreHeadings, RESUME_LANGUAGES, sectionHeading } from "../src/labels";
import { SEED_RESUME } from "../src/seed";
import type { Resume, ResumeLanguage, SectionType } from "../src/types";

const OLD = "Work History";
const FORMATS: ReadonlyArray<CodeFormat> = ["markdown", "yaml", "json"];
const OPTIONS = {
  title: "Imported",
  language: "en",
  templateId: "awal",
} as const;

/** A résumé from before the headings were fixed, with a renamed section. */
function oldResume(language: ResumeLanguage = "en"): Resume {
  return {
    ...SEED_RESUME,
    language,
    sections: A.map(SEED_RESUME.sections, (section) =>
      section.type === "experience" ? { ...section, title: OLD } : section,
    ),
  };
}

function sectionOf(resume: Resume, type: SectionType) {
  return O.getExn(A.find(resume.sections, (section) => section.type === type));
}

function entriesOf(resume: Resume, type: SectionType) {
  return A.map(sectionOf(resume, type).entries, (entry) => entry.fields);
}

const RENAMED: Record<CodeFormat, readonly [string, string]> = {
  markdown: ["## Experience", "## My Jobs {type=experience}"],
  yaml: ["title: Experience", "title: My Jobs"],
  json: ['"title": "Experience"', '"title": "My Jobs"'],
};

describe("the heading of a core section", () => {
  it("is the label of the résumé language, whatever title is stored", () => {
    const section = { ...createEmptySection("experience"), title: OLD };
    expect(sectionHeading(section, "en")).toBe("Experience");
    expect(sectionHeading(section, "id")).toBe("Pengalaman");
    expect(sectionHeading(section, "fr")).toBe("Expérience");
  });

  it("leaves the title of a custom section alone", () => {
    expect(sectionHeading(createCustomSection("rich", OLD), "fr")).toBe(OLD);
    expect(sectionHeading(createCustomSection("list", OLD), "id")).toBe(OLD);
  });

  it.each(RESUME_LANGUAGES)("names its own section type in %s", (language) => {
    for (const [type, heading] of D.toPairs(coreHeadings(language))) {
      expect(typeOfTitle(heading)).toBe(type);
    }
  });
});

describe.each(FORMATS)("the code mode in %s", (format) => {
  it("writes the standard heading for an old title", () => {
    const text = resumeToCodeText(oldResume(), format);
    expect(text).not.toContain(OLD);
    expect(text).toContain(RENAMED[format][0]);
    expect(resumeToCodeText(oldResume("id"), format)).toContain("Pengalaman");
  });

  it("reads its own text back as the same résumé, with no note", async () => {
    const resume = oldResume("fr");
    const text = resumeToCodeText(resume, format);
    const edit = await applyCodeText({ resume, text, format });
    expect(edit.resume).toBe(resume);
    expect(edit.fixedHeading).toBeNull();
  });

  it("ignores another title, keeps every entry, and says so", async () => {
    const [heading, renamed] = RENAMED[format];
    const resume = SEED_RESUME;
    const text = resumeToCodeText(resume, format).replace(heading, renamed);
    expect(text).toContain("My Jobs");
    const edit = await applyCodeText({ resume, text, format });
    // The same object, so the draft stays and the typed text does not change.
    expect(edit.resume).toBe(resume);
    expect(edit.fixedHeading).toEqual({
      title: "My Jobs",
      heading: "Experience",
    });
  });

  it("keeps the note while another part of the text changes", async () => {
    const [heading, renamed] = RENAMED[format];
    const resume = SEED_RESUME;
    const text = resumeToCodeText(resume, format)
      .replace(heading, renamed)
      .replace("TypeScript", "Rust");
    const edit = await applyCodeText({ resume, text, format });
    expect(edit.resume).not.toBe(resume);
    expect(entriesOf(edit.resume, "experience")).toHaveLength(
      A.length(entriesOf(resume, "experience")),
    );
    expect(edit.fixedHeading?.title).toBe("My Jobs");
    expect(resumeToCodeText(edit.resume, format)).not.toContain("My Jobs");
  });

  it("keeps a custom section with the name of a renamed section", async () => {
    const custom = createCustomSection("rich", OLD);
    const resume = {
      ...SEED_RESUME,
      sections: A.append(SEED_RESUME.sections, custom),
    };
    const text = resumeToCodeText(resume, format);
    expect(text).toContain(OLD);
    const edit = await applyCodeText({ resume, text, format });
    expect(edit.resume).toBe(resume);
    expect(edit.fixedHeading).toBeNull();

    const retitled = text.replace(OLD, "Side Work");
    const next = await applyCodeText({ resume, text: retitled, format });
    expect(sectionOf(next.resume, "custom").title).toBe("Side Work");
  });
});

describe("a Markdown heading", () => {
  const read = async (heading: string) => {
    const text = `# Jane Doe\n\n## ${heading}\n\n### Engineer\n\nCompany: Acme\n`;
    const resume = { ...SEED_RESUME, sections: [] };
    return applyCodeText({ resume, text, format: "markdown" });
  };

  it("with no type stays a custom section", async () => {
    const edit = await read(OLD);
    expect(sectionOf(edit.resume, "custom").title).toBe(OLD);
    expect(edit.fixedHeading).toBeNull();
  });

  it.each(["Pengalaman", "Expérience"])(
    "%s reads as the experience section",
    async (heading) => {
      const edit = await read(heading);
      expect(A.length(entriesOf(edit.resume, "experience"))).toBe(1);
      expect(edit.fixedHeading).toEqual({
        title: heading,
        heading: "Experience",
      });
    },
  );
});

describe("an import", () => {
  it.each([
    ["JSON", importResumeFromJson, resumeToJson, "json"],
    ["YAML", importResumeFromYaml, resumeToYaml, "yaml"],
  ] as const)(
    "of a %s file drops a core title and keeps the entries",
    (_name, importFile, write, format) => {
      const [heading, renamed] = RENAMED[format];
      const file = write(SEED_RESUME).replace(heading, renamed);
      const result = importFile(file, OPTIONS);
      if (!result.ok) throw new Error("import failed");
      expect(write(result.resume)).toBe(write(SEED_RESUME));
      expect(sectionOf(result.resume, "experience").title).toBe("Experience");
    },
  );

  it("of a PDF keeps no title for a core section", () => {
    const text = `Jane Doe\njane@doe.dev\n\n${OLD}\n\nEngineer\nAcme\nJan 2020 - Present\n- Built things\n`;
    const { resume } = parseResumeText(text, OPTIONS);
    const section = sectionOf(resume, "experience");
    expect(section.title).toBe("Experience");
    expect(A.length(section.entries)).toBe(1);
  });
});
