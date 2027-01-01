import type { Resume } from "@lanjut/resume";
import { markdownToTiptap } from "@lanjut/resume/interchange/markdown";
import { matchPosting } from "@lanjut/resume/match";
import { measureReadiness } from "@lanjut/resume/readiness";
import { SEED_RESUME } from "@lanjut/resume/seed";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { resumeToPreview } from "@/components/editor/resume-to-preview";
import { resumeToText } from "@/components/editor/resume-to-text";

/** A résumé whose first job has this description. */
function withDescription(markdown: string): Resume {
  return {
    ...SEED_RESUME,
    sections: SEED_RESUME.sections.map((section) => {
      if (section.type !== "experience") return section;
      const [first] = section.entries;
      const description = {
        kind: "richtext" as const,
        value: markdownToTiptap(markdown),
      };
      const fields = { ...first.fields, description };
      return { ...section, entries: [{ ...first, fields }] };
    }),
  };
}

describe("a sub-point in the checks", () => {
  it("is a word of its own for the match", () => {
    const text = resumeToText(
      resumeToPreview(withDescription("- Paint\n  - Zebra")),
    );
    expect(O.getExn(matchPosting("Paint Zebra", text)).score).toBe(100);
    expect(O.getExn(matchPosting("PaintZebra", text)).score).toBe(0);
  });

  it("counts as a line of its own for the bullets", () => {
    const bullets = (markdown: string) =>
      measureReadiness(withDescription(markdown)).checks.find(
        (check) => check.id === "bullets",
      )?.done;
    const flat = "- Painted the harbour walls";
    const deep = `${flat}\n  - Mixed the blue paint\n    - Sorted all the ropes`;
    expect(bullets(flat)).toBe(false);
    expect(bullets(deep)).toBe(true);
  });
});
