import { type Resume, SEED_RESUME } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import {
  customBodyBlockId,
  entryIndex,
  isTextEmpty,
  type PageTextAddress,
  pageTextAddress,
  pageTextName,
  printedText,
  readPageText,
  SUMMARY_BLOCK_ID,
  withHeldLines,
  withPageText,
} from "@/lib/page-text";

const paragraph = (text?: string): JSONContent => ({
  type: "paragraph",
  ...(text !== undefined && { content: [{ type: "text", text }] }),
});
const item = (text?: string): JSONContent => ({
  type: "listItem",
  content: [paragraph(text)],
});
const doc = (...content: JSONContent[]): JSONContent => ({
  type: "doc",
  content,
});
const rich = (value: JSONContent) => ({ kind: "richtext" as const, value });
const plain = (value: string) => ({ kind: "plain" as const, value });

const RESUME: Resume = {
  ...SEED_RESUME,
  sections: [
    {
      id: "s-summary",
      type: "summary",
      title: "Summary",
      entries: [{ id: "e-sum", fields: { body: rich(doc(paragraph("Hi"))) } }],
    },
    {
      id: "s-exp",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "job-1",
          fields: {
            title: plain("Senior Software Engineer"),
            company: plain("Acme"),
            description: rich(doc(paragraph("Built it"))),
          },
        },
        { id: "job-2", fields: { description: rich(doc(paragraph("Two"))) } },
      ],
    },
    {
      id: "s-edu",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "school",
          fields: {
            degree: plain("BSc"),
            institution: plain("MIT"),
            details: rich(doc(paragraph("Honors"))),
          },
        },
      ],
    },
    {
      id: "s-rich",
      type: "custom",
      variant: "rich",
      title: "Awards",
      entries: [{ id: "e-rich", fields: { body: rich(doc(paragraph("A"))) } }],
    },
    {
      id: "s-list",
      type: "custom",
      variant: "list",
      title: "Talks",
      entries: [
        {
          id: "talk",
          fields: {
            title: plain("Keynote"),
            subtitle: plain(" "),
            description: rich(doc(paragraph("B"))),
          },
        },
      ],
    },
    {
      id: "s-skills",
      type: "skills",
      title: "Skills",
      entries: [{ id: "skill", fields: { name: plain("Go") } }],
    },
  ],
};

const addressOf = (blockId: string): PageTextAddress =>
  O.getExn(pageTextAddress(RESUME, blockId));

describe("pageTextAddress", () => {
  it("finds the text that each kind of block draws", () => {
    expect(addressOf(SUMMARY_BLOCK_ID)).toEqual({
      sectionId: "s-summary",
      entryId: "e-sum",
      field: "body",
    });
    expect(addressOf("job-1").field).toBe("description");
    expect(addressOf("school").field).toBe("details");
    expect(addressOf(customBodyBlockId("s-rich")).entryId).toBe("e-rich");
    expect(addressOf("talk").sectionId).toBe("s-list");
  });

  it("gives none for a block without a text to edit", () => {
    expect(O.isNone(pageTextAddress(RESUME, "header"))).toBe(true);
    expect(O.isNone(pageTextAddress(RESUME, "skill"))).toBe(true);
    expect(O.isNone(pageTextAddress(RESUME, "summary-heading"))).toBe(true);
  });
});

describe("withPageText", () => {
  it("replaces one text and leaves the rest as it was", () => {
    const address = addressOf("job-1");
    const next = withPageText(RESUME, address, doc(paragraph("New")));
    expect(readPageText(next, address)).toEqual(doc(paragraph("New")));
    expect(readPageText(next, addressOf("job-2"))).toEqual(
      doc(paragraph("Two")),
    );
    expect(next.sections[1]?.entries[0]?.fields.company).toEqual(plain("Acme"));
    expect(next.sections[0]).toBe(RESUME.sections[0]);
  });

  it("changes nothing for a text that is gone or hidden", () => {
    const gone = { ...addressOf("job-1"), entryId: "other" };
    expect(withPageText(RESUME, gone, doc())).toBe(RESUME);
    const hidden: Resume = {
      ...RESUME,
      sections: RESUME.sections.map((section) => ({
        ...section,
        hidden: true,
      })),
    };
    expect(withPageText(hidden, addressOf("job-1"), doc())).toBe(hidden);
  });
});

describe("pageTextName", () => {
  it("names a text by its kind and its entry", () => {
    expect(pageTextName(RESUME, addressOf("job-1"))).toEqual({
      kind: "description",
      subject: "Senior Software Engineer, Acme",
    });
    expect(pageTextName(RESUME, addressOf("school"))).toEqual({
      kind: "details",
      subject: "BSc, MIT",
    });
    expect(pageTextName(RESUME, addressOf(SUMMARY_BLOCK_ID)).kind).toBe(
      "summary",
    );
    expect(
      pageTextName(RESUME, addressOf(customBodyBlockId("s-rich"))),
    ).toEqual({ kind: "custom", subject: "Awards" });
  });

  it("leaves out the parts that the person did not fill in", () => {
    expect(pageTextName(RESUME, addressOf("talk")).subject).toBe("Keynote");
    expect(pageTextName(RESUME, addressOf("job-2")).subject).toBe("");
  });
});

describe("printedText", () => {
  it("drops the empty lines that the page does not print", () => {
    const stored = doc(
      paragraph(),
      paragraph("One"),
      { type: "bulletList", content: [item("a"), item(), item(" ")] },
      { type: "orderedList", content: [item()] },
    );
    expect(printedText(stored)).toEqual(
      doc(paragraph("One"), { type: "bulletList", content: [item("a")] }),
    );
  });

  it("keeps one empty line for an empty text", () => {
    expect(printedText(doc()).content).toHaveLength(1);
    expect(isTextEmpty(printedText(doc(paragraph())))).toBe(true);
  });
});

describe("withHeldLines", () => {
  const address = addressOf("job-1");
  const held = (value: JSONContent) =>
    O.getExn(
      readPageText(
        withHeldLines(withPageText(RESUME, address, value), address),
        address,
      ),
    );

  it("gives an empty line and an empty item a height", () => {
    const next = held(
      doc(paragraph("One"), paragraph(), {
        type: "bulletList",
        content: [item("a"), item()],
      }),
    );
    expect(next.content?.[0]).toEqual(paragraph("One"));
    expect(next.content?.[1]).toEqual(paragraph("\u200b"));
    expect(next.content?.[2]?.content?.[1]).toEqual(item("\u200b"));
  });

  it("keeps the place of a text that became empty", () => {
    expect(held(doc(paragraph()))).toEqual(doc(paragraph("\u200b")));
    expect(held(doc())).toEqual(doc(paragraph("\u200b")));
  });

  it("returns the same résumé when no line is empty", () => {
    expect(withHeldLines(RESUME, address)).toBe(RESUME);
  });
});

describe("entryIndex", () => {
  it("finds the entry by its id, whatever the order of the form", () => {
    const items = [{ entryId: "job-2" }, { entryId: "job-1" }];
    expect(entryIndex(items, addressOf("job-1"))).toBe(1);
    expect(O.isNone(entryIndex([], addressOf("job-1")))).toBe(true);
  });
});
