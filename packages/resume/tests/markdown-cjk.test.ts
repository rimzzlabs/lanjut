import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import { applyCodeText, resumeToCodeText } from "../src/interchange/code-edit";
import { SEED_RESUME_ZH } from "../src/seed-zh";
import type { Resume } from "../src/types";

function withSummary(resume: Resume, content: JSONContent[]): Resume {
  return {
    ...resume,
    sections: resume.sections.map((section) =>
      section.type !== "summary"
        ? section
        : {
            ...section,
            entries: section.entries.map((entry) => ({
              ...entry,
              fields: {
                ...entry.fields,
                body: {
                  kind: "richtext" as const,
                  value: {
                    type: "doc",
                    content: [{ type: "paragraph", content }],
                  },
                },
              },
            })),
          },
    ),
  };
}

const bold = (text: string): JSONContent => ({
  type: "text",
  text,
  marks: [{ type: "bold" }],
});
const italic = (text: string): JSONContent => ({
  type: "text",
  text,
  marks: [{ type: "italic" }],
});
const plain = (text: string): JSONContent => ({ type: "text", text });

async function readsBack(resume: Resume): Promise<boolean> {
  const text = resumeToCodeText(resume, "markdown");
  const edit = await applyCodeText({ resume, text, format: "markdown" });
  return edit.parsed.ok && edit.resume === resume;
}

describe("Markdown emphasis next to Chinese text", () => {
  it("closes bold that ends in punctuation before a Chinese character", async () => {
    const resume = withSummary(SEED_RESUME_ZH, [
      plain("使 "),
      bold("85%"),
      plain("的参加者提高一个等级。"),
    ]);
    expect(resumeToCodeText(resume, "markdown")).toContain("**85%**的参加者");
    expect(await readsBack(resume)).toBe(true);
  });

  it("opens bold that starts with punctuation after a Chinese character", async () => {
    const resume = withSummary(SEED_RESUME_ZH, [
      plain("负责"),
      bold("「支付」"),
      plain("模块。"),
    ]);
    expect(await readsBack(resume)).toBe(true);
  });

  it("closes italics that end in punctuation before a Chinese character", async () => {
    const resume = withSummary(SEED_RESUME_ZH, [
      plain("提升了"),
      italic("40%"),
      plain("的效率。"),
    ]);
    expect(await readsBack(resume)).toBe(true);
  });
});
