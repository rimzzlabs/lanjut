import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "../src/interchange/markdown";
import { countPlaceholders } from "../src/letter/template-body";
import { richLines } from "../src/readiness-sample";
import {
  DEEPEST_LEVEL,
  isRichEmpty,
  tiptapToRichBlocks,
} from "../src/rich-content";
import { printedLists, richBlocksToText } from "../src/rich-rows";

const p = (text = ""): JSONContent =>
  text === ""
    ? { type: "paragraph" }
    : { type: "paragraph", content: [{ type: "text", text }] };
const li = (...content: (string | JSONContent)[]): JSONContent => ({
  type: "listItem",
  content: content.map((one) => (typeof one === "string" ? p(one) : one)),
});
const ul = (...content: JSONContent[]): JSONContent => ({
  type: "bulletList",
  content,
});
const ol = (...content: JSONContent[]): JSONContent => ({
  type: "orderedList",
  content,
});
const from = (start: unknown, ...content: JSONContent[]): JSONContent => ({
  type: "orderedList",
  attrs: { start },
  content,
});
const doc = (...content: JSONContent[]): JSONContent => ({
  type: "doc",
  content,
});
const txt = (...content: JSONContent[]) =>
  richBlocksToText(tiptapToRichBlocks(doc(...content)));

describe("the .txt lines of a list", () => {
  it("keeps a flat list of dots as it was", () => {
    expect(txt(p("Intro"), ul(li("One"), li(""), li("Two")))).toEqual([
      "Intro",
      "- One",
      "- Two",
    ]);
  });

  it("goes in by two spaces for each level, also from level 4 on", () => {
    const list = ul(li("A", ul(li("B", ul(li("C", ul(li("D"))))), li("E"))));
    expect(txt(list)).toEqual([
      "- A",
      "  - B",
      "    - C",
      "      - D",
      "  - E",
    ]);
  });

  it("prints the numbers of the editor", () => {
    expect(txt(from(3, li("C"), li("D")), p("Then"), from(5, li("E")))).toEqual(
      ["3. C", "4. D", "Then", "5. E"],
    );
  });

  it("counts on after a sub-list, and from 1 in a sub-list", () => {
    const list = ol(li("A", ol(li("a"), li("b"))), li("B", ul(li("dot"))));
    expect(txt(list)).toEqual(["1. A", "  1. a", "  2. b", "2. B", "  - dot"]);
  });

  it("puts a second paragraph under the text of its item", () => {
    const list = from(9, li("A", "more"), li("B", "more", ul(li("C", "end"))));
    expect(txt(list, ul(li("D", "more")))).toEqual([
      "9. A",
      "   more",
      "10. B",
      "    more",
      "  - C",
      "    end",
      "- D",
      "  more",
    ]);
  });

  it("moves a sub-list with no text above it one level up", () => {
    const list = ol(li("A"), li("", ul(li("x", ul(li("y"))))), li("B"));
    expect(txt(list)).toEqual(["1. A", "- x", "  - y", "2. B"]);
  });

  it("counts from 1 for a first number that is broken", () => {
    for (const start of [-2, 1.5, "x", null, Number.NaN, 1e12]) {
      expect(txt(from(start, li("A")))).toEqual(["1. A"]);
    }
    expect(txt(from(0, li("A")))).toEqual(["0. A"]);
  });
});

describe("printedLists", () => {
  const printed = (list: JSONContent) =>
    tiptapToRichBlocks(doc(list)).flatMap((block) =>
      block.type === "list" ? printedLists(block) : [],
    );

  it("gives a list back that has a text in each item", () => {
    const list = ol(li("A", ul(li("a"))), li("B"));
    expect(printed(list)).toEqual(tiptapToRichBlocks(doc(list)));
  });

  it("joins a sub-list with no text above it to a list of the same kind", () => {
    const list = ul(li("A"), li("", ul(li("x"))), li("B"));
    expect(printed(list)).toEqual(
      tiptapToRichBlocks(doc(ul(li("A"), li("x"), li("B")))),
    );
  });

  it("goes on with the numbers after a list of dots between them", () => {
    const list = ol(li("A"), li("", ul(li("x"))), li("B"));
    expect(printed(list).map((one) => [one.ordered, one.start])).toEqual([
      [true, 1],
      [false, 1],
      [true, 2],
    ]);
  });
});

describe("a very deep document", () => {
  const nested = (depth: number) => {
    let value = ul(li("L1"));
    for (let level = 2; level <= depth; level += 1) {
      value = ul(li(`L${level}`, value));
    }
    return value;
  };

  it("keeps every word and stops at the deepest level", () => {
    const lines = txt(nested(5000));
    expect(lines).toHaveLength(5000);
    expect(lines.at(-1)).toBe(`${"  ".repeat(DEEPEST_LEVEL - 1)}- L1`);
  });

  it("reads back from Markdown in the form that it prints", () => {
    const text = tiptapToMarkdown(doc(nested(200)));
    expect(tiptapToMarkdown(markdownToTiptap(text))).toBe(text);
  });

  it("reads a text with thousands of levels", () => {
    const text = Array.from(
      { length: 3000 },
      (_, index) => `${" ".repeat(index * 2)}- L${index}`,
    ).join("\n");
    const lines = richBlocksToText(tiptapToRichBlocks(markdownToTiptap(text)));
    expect(lines).toHaveLength(3000);
  });

  it("reads broken nodes without a throw", () => {
    const broken = doc(
      { type: "bulletList" },
      { type: "bulletList", content: [ul(li("A")), { type: "listItem" }] },
      { type: "orderedList", content: [{ type: "text", text: "B" }] },
    );
    expect(() => tiptapToRichBlocks(broken)).not.toThrow();
    expect(txt(broken).join(" ")).toContain("A");
  });
});

describe("the parts of a list that other checks read", () => {
  const list = ul(li("Led the team", "over two years", ul(li("Ten people"))));

  it("gives each sub-point and each paragraph as a line of its own", () => {
    expect(richLines({ kind: "richtext", value: doc(list) })).toEqual([
      "Led the team",
      "over two years",
      "Ten people",
    ]);
  });

  it("finds a placeholder in a sub-point", () => {
    expect(countPlaceholders(doc(ul(li("A", ul(li("At [Company]"))))))).toBe(1);
  });

  it("is not empty while only a sub-point has text", () => {
    expect(isRichEmpty(tiptapToRichBlocks(doc(ul(li("", ul(li("x")))))))).toBe(
      false,
    );
    expect(isRichEmpty(tiptapToRichBlocks(doc(ul(li("", ul(li("")))))))).toBe(
      true,
    );
  });
});
