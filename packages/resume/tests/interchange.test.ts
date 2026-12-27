import { describe, expect, it } from "vitest";
import {
  importResumeFromJson,
  importResumeFromYaml,
} from "../src/interchange/import-file";
import { parseResumeJson, resumeToJson } from "../src/interchange/json";
import { resumeToYaml } from "../src/interchange/yaml";
import { SAMPLE_RESUME_LIST } from "../src/samples";

const OPTIONS = {
  title: "Imported",
  language: "en",
  templateId: "awal",
} as const;

describe("JSON and YAML interchange", () => {
  // An import gives every section, entry, and link a new id, so the check
  // compares the text that each copy writes.
  it.each(SAMPLE_RESUME_LIST.map((resume, index) => [index, resume] as const))(
    "reads sample %i back from its own JSON and YAML",
    (_index, resume) => {
      const json = resumeToJson(resume);
      const fromJson = importResumeFromJson(json, OPTIONS);
      const fromYaml = importResumeFromYaml(resumeToYaml(resume), OPTIONS);
      if (!fromJson.ok || !fromYaml.ok) throw new Error("import failed");

      expect(resumeToJson(fromJson.resume)).toBe(json);
      expect(resumeToJson(fromYaml.resume)).toBe(json);
    },
  );

  it("names a syntax error and refuses a file of another shape", () => {
    const broken = parseResumeJson("{ not json");
    expect(broken.ok).toBe(false);
    if (!broken.ok) expect(broken.kind).toBe("syntax");

    expect(importResumeFromJson('{"title": 3}', OPTIONS)).toEqual({
      ok: false,
    });
  });
});
