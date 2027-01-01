import { type Resume, SEED_RESUME } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import {
  customBodyBlockId,
  entryIndex,
  goesBack,
  isMenuPart,
  type PagePart,
  type PageTextAddress,
  pageLinkAddress,
  pageTextAddress,
  pageTextId,
  readPageLine,
  readPageText,
  SUMMARY_BLOCK_ID,
  withPageText,
} from "@/lib/page-text";
import { pageTextName, pageTextSubject } from "@/lib/page-text-names";
import {
  isPrintedEmpty,
  isTextEmpty,
  lineDocument,
  printedText,
  singleLine,
  withHeldLines,
} from "@/lib/page-text-print";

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
  O.getExn(pageTextAddress(RESUME, { blockId, part: "body" }));

describe("isMenuPart", () => {
  it("is true for a date and a level only", () => {
    expect(isMenuPart("endDate")).toBe(true);
    expect(isMenuPart("level")).toBe(true);
    expect(isMenuPart("title")).toBe(false);
  });
});

describe("pageTextAddress", () => {
  it("finds the text that each kind of block draws", () => {
    expect(addressOf(SUMMARY_BLOCK_ID)).toEqual({
      kind: "entry",
      sectionId: "s-summary",
      entryId: "e-sum",
      field: "body",
    });
    expect(addressOf("job-1")).toMatchObject({ field: "description" });
    expect(addressOf("school")).toMatchObject({ field: "details" });
    expect(addressOf(customBodyBlockId("s-rich"))).toMatchObject({
      entryId: "e-rich",
    });
    expect(addressOf("talk")).toMatchObject({ sectionId: "s-list" });
  });

  it("gives none for a block without a text to edit", () => {
    expect(
      O.isNone(pageTextAddress(RESUME, { blockId: "header", part: "body" })),
    ).toBe(true);
    expect(
      O.isNone(pageTextAddress(RESUME, { blockId: "skill", part: "body" })),
    ).toBe(true);
    expect(
      O.isNone(
        pageTextAddress(RESUME, { blockId: "summary-heading", part: "body" }),
      ),
    ).toBe(true);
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
    const gone = { ...addressOf("job-1"), entryId: "other" } as PageTextAddress;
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

  it("drops the empty lines at each level, and keeps the item of a sub-list", () => {
    const sub = { type: "bulletList", content: [item(), item("a")] };
    const lone = { type: "listItem", content: [paragraph(), sub] };
    const full = {
      type: "listItem",
      content: [paragraph("One"), paragraph(), sub],
    };
    const printed = { type: "bulletList", content: [item("a")] };
    expect(
      printedText(doc({ type: "orderedList", content: [lone, full] })),
    ).toEqual(
      doc({
        type: "orderedList",
        content: [
          { type: "listItem", content: [{ type: "paragraph" }, printed] },
          { type: "listItem", content: [paragraph("One"), printed] },
        ],
      }),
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

  it("gives an empty sub-point a height", () => {
    const sub = { type: "bulletList", content: [item()] };
    const outer = { type: "listItem", content: [paragraph("One"), sub] };
    const next = held(doc({ type: "bulletList", content: [outer] }));
    expect(next.content?.[0]?.content?.[0]?.content?.[1]?.content).toEqual([
      item("\u200b"),
    ]);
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

describe("the plain texts of the page", () => {
  const at = (blockId: string, part: PagePart, itemId?: string) =>
    pageTextAddress(RESUME, { blockId, part, itemId });
  const line = (resume: Resume, address: PageTextAddress) =>
    O.getExn(readPageLine(resume, address));

  it("finds the stored field behind each part, whatever its section calls it", () => {
    const fieldAt = (blockId: string, part: PagePart) => {
      const address = O.getExn(at(blockId, part));
      return address.kind === "entry" ? address.field : address.kind;
    };
    expect(fieldAt("job-1", "subtitle")).toBe("company");
    expect(fieldAt("job-1", "context")).toBe("companyContext");
    expect(fieldAt("school", "title")).toBe("degree");
    expect(fieldAt("talk", "subtitle")).toBe("subtitle");
    expect(at("header", "headline")).toEqual({
      kind: "header",
      field: "jobTitle",
    });
    expect(at("header", "contact", "link-1")).toEqual({
      kind: "link",
      linkId: "link-1",
    });
    expect(at("skills-body", "itemName", "skill")).toMatchObject({
      entryId: "skill",
      field: "name",
    });
  });

  it("gives the name one address", () => {
    expect(at("header", "name")).toEqual({ kind: "name" });
  });

  it("gives none for a text that the app writes", () => {
    expect(O.isNone(at("experience-heading", "heading"))).toBe(true);
    expect(O.isNone(at("school", "context"))).toBe(true);
    expect(O.isNone(at("skills-body", "itemName", "gone"))).toBe(true);
  });

  it("gives no level while the section hides its levels", () => {
    expect(O.isSome(at("skills-body", "level", "skill"))).toBe(true);
    const hidden: Resume = {
      ...RESUME,
      sections: RESUME.sections.map((section) => ({
        ...section,
        showProficiency: false,
      })),
    };
    const place = {
      blockId: "skills-body",
      part: "level",
      itemId: "skill",
    } as const;
    expect(O.isNone(pageTextAddress(hidden, place))).toBe(true);
  });

  it("writes the title of a custom section, of either layout", () => {
    for (const id of ["s-rich", "s-list"]) {
      const address = O.getExn(at(`custom-${id}-heading`, "heading"));
      const next = withPageText(RESUME, address, "Prizes ");
      expect(line(next, address)).toBe("Prizes ");
    }
  });

  it("writes a header field, and an older province joins the city", () => {
    const place = { kind: "header", field: "city" } as const;
    const old = {
      ...RESUME,
      header: {
        fields: { city: plain("Serang"), province: plain("Banten") },
      },
    };
    expect(line(old, place)).toBe("Serang, Banten");
    const next = withPageText(old, place, "Bandung");
    expect(line(next, place)).toBe("Bandung");
    expect(next.header.fields.province).toEqual(plain(""));
  });

  it("replaces one link and keeps the others", () => {
    const link = { id: "a", platform: "website", url: "a.com" } as const;
    const other = { id: "b", platform: "github", url: "b" } as const;
    const resume = {
      ...RESUME,
      header: { fields: {}, links: [link, other] },
    };
    const next = withPageText(
      resume,
      { kind: "link", linkId: "a" },
      { ...link, url: "z.com" },
    );
    expect(next.header.links).toEqual([{ ...link, url: "z.com" }, other]);
    const gone = { kind: "link", linkId: "c" } as const;
    expect(withPageText(resume, gone, link)).toBe(resume);
  });

  it("finds the address behind a company, and none behind a job title", () => {
    const linkOf = (blockId: string, part: PagePart) =>
      pageLinkAddress(RESUME, { blockId, part });
    expect(linkOf("job-1", "subtitle")).toMatchObject({ field: "website" });
    expect(O.isNone(linkOf("job-1", "title"))).toBe(true);
    expect(O.isNone(linkOf("school", "subtitle"))).toBe(true);
  });

  it("names a text by the rest of its entry", () => {
    const company = O.getExn(at("job-1", "subtitle"));
    expect(pageTextSubject(RESUME, company)).toBe("Senior Software Engineer");
    const skill = O.getExn(at("skills-body", "level", "skill"));
    expect(pageTextSubject(RESUME, skill)).toBe("Go");
  });

  it("gives each contact of the header its own id", () => {
    const id = (itemId: string) =>
      pageTextId({ blockId: "header", part: "contact", itemId });
    expect(id("email")).not.toBe(id("phone"));
  });

  it("holds the place of a value that became empty", () => {
    const address = O.getExn(at("job-1", "title"));
    const empty = withPageText(RESUME, address, " ");
    expect(isPrintedEmpty(empty, address)).toBe(true);
    expect(line(withHeldLines(empty, address), address)).toBe("\u200b");
    expect(withHeldLines(RESUME, address)).toBe(RESUME);
  });

  it("turns a value and a paste into one line", () => {
    expect(lineDocument(" Go ").content).toEqual([
      { type: "text", text: "Go" },
    ]);
    expect(lineDocument(" ").content).toEqual([]);
    expect(singleLine("  a\n\n b\tc ")).toBe("a b c");
  });
});

describe("the name", () => {
  const address = { kind: "name" } as const;
  const named = (firstName: string, lastName: string) =>
    withPageText(SEED_RESUME, address, { firstName, lastName });

  it("reads as one text, in the order of the résumé's language", () => {
    const resume = named("晓雯", "林");
    expect(readPageLine(resume, address)).toEqual(O.Some("晓雯 林"));
    const chinese = { ...resume, language: "zh" } as const;
    expect(readPageLine(chinese, address)).toEqual(O.Some("林晓雯"));
  });

  it("is the same résumé when the halves are the same", () => {
    const resume = named("Mary Jane", "Smith");
    const same = { firstName: "Mary Jane", lastName: "Smith" };
    expect(withPageText(resume, address, same)).toBe(resume);
  });

  it("goes back when it is empty or has only spaces, and no other text does", () => {
    expect(goesBack(address, "")).toBe(true);
    expect(goesBack(address, "  ")).toBe(true);
    expect(goesBack(address, "A")).toBe(false);
    expect(goesBack({ kind: "header", field: "jobTitle" }, "")).toBe(false);
  });
});
