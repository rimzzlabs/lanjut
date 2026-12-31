import { A, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import { createEmptyResume, emptyRichTextValue } from "../src/factory";
import { createLetter, duplicateForCompany } from "../src/letter/create-letter";
import type { CoverLetter } from "../src/letter/letter";
import { LETTER_TEMPLATES } from "../src/letter/letter-template";
import {
  letterContent,
  type ResolvedLetter,
  resolveLetter,
} from "../src/letter/resolve-letter";
import {
  countPlaceholders,
  placeholderSpans,
} from "../src/letter/template-body";
import { tiptapToRichBlocks } from "../src/rich-content";
import { richBlocksToText } from "../src/rich-rows";
import { SAMPLE_RESUME_LIST } from "../src/samples";
import { SEED_RESUME } from "../src/seed";
import { plain } from "../src/seed-runs";
import type { Entry, Resume, ResumeLanguage } from "../src/types";

const LANGUAGES = Object.keys(
  LETTER_TEMPLATES,
) as ReadonlyArray<ResumeLanguage>;
const EMPTY = createEmptyResume("Mine");
const JOB = { company: "Northwind", role: "Platform engineer" };

const newLetter = (application?: typeof JOB) =>
  createLetter({ resumeId: "r", date: "2026-12-30", application });
const textOf = (letter: { body?: JSONContent }) =>
  A.join(richBlocksToText(tiptapToRichBlocks(letter.body)), "\n");
const shown = (letter: CoverLetter, resume: Resume = EMPTY) =>
  textOf(resolveLetter(letter, resume));

/** Stores a change of the letter as the editor does. */
const edited = (
  letter: CoverLetter,
  change: Partial<ResolvedLetter>,
  resume: Resume = EMPTY,
) => letterContent({ ...resolveLetter(letter, resume), ...change });

const doc = (text: string): JSONContent => ({
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text }] }],
});

function job(id: string, fields: Record<string, string>): Entry {
  return {
    id,
    fields: Object.fromEntries(
      Object.entries(fields).map(([key, value]) => [key, plain(value)]),
    ),
  };
}

function resumeWith(entries: ReadonlyArray<Entry>, headline = ""): Resume {
  const fields = { ...EMPTY.header.fields, jobTitle: plain(headline) };
  return {
    ...EMPTY,
    header: { ...EMPTY.header, fields },
    sections: [{ id: "s", type: "experience", title: "", entries }],
  };
}

describe("the text of a new letter", () => {
  it.each(LANGUAGES)("is short and complete in %s", (language) => {
    const text = shown(newLetter(), { ...EMPTY, language });
    const paragraphs = S.split(text, "\n");
    expect(paragraphs).toHaveLength(3);
    const isChinese = language === "zh";
    const size = isChinese ? text.length : text.split(/\s+/).length;
    expect(size).toBeGreaterThanOrEqual(isChinese ? 200 : 120);
    expect(size).toBeLessThanOrEqual(isChinese ? 320 : 170);
    expect(text).not.toMatch(/—|undefined/);
    // Every bracket is one of ours, so each one is marked and counted.
    expect(
      countPlaceholders(
        resolveLetter(newLetter(), { ...EMPTY, language }).body,
      ),
    ).toBe(6);
    expect(text.match(/\[/g)).toHaveLength(6);
  });

  it.each(LANGUAGES)("takes every known fact in %s", (language) => {
    const own = resumeWith([
      job("1", { title: "Site lead", company: "Fabrikam Inc." }),
    ]);
    const text = shown(newLetter(JOB), { ...own, language });
    for (const fact of ["Northwind", "Platform engineer", "Site lead"]) {
      expect(text).toContain(fact);
    }
    expect(text).toContain("Fabrikam Inc.");
    expect(text).not.toContain("..");
    expect(placeholderSpans(text)).toHaveLength(2);
  });

  it("takes the newest job, and the one that goes on first", () => {
    const old = {
      title: "Clerk",
      company: "Contoso",
      startDate: "Jan 2015",
      endDate: "Dec 2018",
    };
    const last = {
      title: "Lead",
      company: "Fabrikam",
      startDate: "Mar 2019",
      endDate: "Present",
    };
    const resume = resumeWith([job("1", old), job("2", last)]);
    expect(shown(newLetter(), resume)).toContain("is Lead at Fabrikam.");
  });

  it("takes the headline when the résumé has no job", () => {
    const text = shown(newLetter(), resumeWith([], "Nursing graduate"));
    expect(text).toContain("My professional background: Nursing graduate.");
    expect(text).not.toContain("[employer]");
  });

  it("takes nothing from a sample", () => {
    for (const sample of SAMPLE_RESUME_LIST) {
      const { body } = resolveLetter(newLetter(), sample);
      expect(countPlaceholders(body)).toBe(6);
    }
  });

  it("takes nothing from an entry whose text is still the sample's", () => {
    const sections = A.map(SEED_RESUME.sections, (section) => ({
      ...section,
      entries: A.map(section.entries, (entry) => ({
        ...entry,
        fields: { ...entry.fields, title: plain("My title") },
      })),
    }));
    const text = shown(newLetter(), { ...SEED_RESUME, sections });
    expect(text).not.toContain("My title");
  });
});

describe("the template, until the person edits it", () => {
  it("is not stored, and follows the language", () => {
    const letter = newLetter(JOB);
    expect(letter.body).toBeUndefined();
    const stored = edited(letter, { greeting: "Dear Ana," });
    expect(stored.body).toBeUndefined();
    expect(stored).not.toHaveProperty("template");
    expect(shown(stored, { ...EMPTY, language: "fr" })).toContain(
      "Je vous adresse",
    );
  });

  it("follows the company that the person types", () => {
    const { recipient } = newLetter();
    const letter = edited(newLetter(), {
      recipient: { ...recipient, company: "Contoso" },
    });
    expect(shown(letter)).toContain("at Contoso.");
    expect(shown(letter)).not.toContain("[Company]");
  });

  it("is the person's from the first edit, and changes no more by itself", () => {
    const text = "I like [Company].";
    const own = edited(newLetter(), { body: doc(text) });
    const moved = edited(own, {
      recipient: { ...own.recipient, company: "Contoso" },
    });
    expect(shown(moved, { ...EMPTY, language: "de" })).toBe(text);
    // The same words, typed again, are the person's too.
    const { body } = resolveLetter(newLetter(), EMPTY);
    const again = edited(own, { body: structuredClone(body) });
    expect(shown(again, { ...EMPTY, language: "de" })).toBe(textOf({ body }));
  });

  it("stays empty when the person empties it", () => {
    const own = edited(newLetter(JOB), { body: emptyRichTextValue() });
    expect(own.body).toEqual(emptyRichTextValue());
    expect(shown(own, { ...EMPTY, language: "es" })).toBe("");
  });

  it("starts fresh in a duplicate, and a text of the person stays", () => {
    const untouched = duplicateForCompany(newLetter(JOB), "2027-01-01");
    expect(shown(untouched)).toContain("[role] at [Company]");
    const own = { ...newLetter(JOB), body: doc("Mine.") };
    expect(shown(duplicateForCompany(own, "2027-01-01"))).toBe("Mine.");
  });
});

describe("the placeholders that are left", () => {
  it("counts the ones of every language, and no other bracket", () => {
    expect(placeholderSpans("[Company], [Entreprise], [sic], [TODO]")).toEqual([
      { from: 0, to: 9 },
      { from: 11, to: 23 },
    ]);
  });

  it("finds one with a part in bold", () => {
    const bold = { type: "text", text: "Comp", marks: [{ type: "bold" }] };
    const parts = [
      { type: "text", text: "At [" },
      bold,
      { type: "text", text: "any]" },
    ];
    const body = {
      type: "doc",
      content: [{ type: "paragraph", content: parts }],
    };
    expect(countPlaceholders(body)).toBe(1);
  });
});
