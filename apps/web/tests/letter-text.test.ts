import { SAMPLE_RESUMES } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { createProfile } from "@lanjut/resume/profile";
import { describe, expect, it } from "vitest";
import {
  allLetterBlocks,
  buildLetterBlocks,
} from "@/components/letter/letter-blocks";
import { letterPushCss } from "@/components/letter/letter-push-css";
import { letterToPreview } from "@/components/letter/letter-to-preview";
import { letterToText } from "@/components/letter/letter-to-text";

function letter(changes: Partial<CoverLetter> = {}): CoverLetter {
  return {
    ...createLetter({
      title: "Letter",
      date: "2026-12-30",
      profile: createProfile("Profile"),
      language: "en",
      resume: SAMPLE_RESUMES.en,
      application: { company: "Northwind", role: "Platform engineer" },
    }),
    ...changes,
  };
}

const BODY = {
  type: "doc",
  content: [
    { type: "paragraph", content: [{ type: "text", text: "Why this job." }] },
    { type: "paragraph" },
    {
      type: "bulletList",
      content: [
        {
          type: "listItem",
          content: [
            { type: "paragraph", content: [{ type: "text", text: "Proof." }] },
          ],
        },
      ],
    },
  ],
};

describe("the parts of a letter", () => {
  it("writes the text in reading order, with a blank line between parts", () => {
    const text = letterToText(letterToPreview(letter({ body: BODY })));
    expect(text.slice(text.indexOf("December"))).toBe(
      [
        "December 30, 2026",
        "Northwind",
        "Application for Platform engineer",
        "Dear Hiring Manager,",
        "Why this job.",
        "- Proof.",
        "Sincerely,\nJohn Doe\n",
      ].join("\n\n"),
    );
  });

  it("leaves every empty part out of a print", () => {
    const preview = letterToPreview(
      letter({
        date: "",
        subject: " ",
        recipient: { ...letter().recipient, company: "" },
      }),
    );
    expect(buildLetterBlocks(preview).map((block) => block.kind)).toEqual([
      "header",
      "greeting",
      "signOff",
    ]);
    expect(allLetterBlocks(preview)).toHaveLength(7);
  });
});

describe("letterPushCss", () => {
  it("writes no rule for a paragraph that stays in its place", () => {
    const push = { before: 0, cuts: [] };
    expect(letterPushCss("#a", [{ path: [0], push }])).toBe("");
  });

  it("moves a list item and opens a room inside a long paragraph", () => {
    const css = letterPushCss("#a", [
      { path: [1, 0], push: { before: 30, cuts: [] } },
      { path: [2], push: { before: 0, cuts: [{ at: 40, room: 25 }] } },
    ]);
    expect(css).toContain(
      "#a .letter-body > :nth-child(2) > :nth-child(1){padding-top:30px}",
    );
    expect(css).toContain(
      "height:65px;shape-outside:polygon(0 40px, 100% 40px",
    );
  });
});
