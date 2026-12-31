import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import { applyCodeText, resumeToCodeText } from "../src/interchange/code-edit";
import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "../src/interchange/markdown";
import { tiptapToRichBlocks } from "../src/rich-content";
import { richBlocksToText } from "../src/rich-rows";
import { SEED_RESUME } from "../src/seed";
import type { Resume } from "../src/types";

const p = (text: string): JSONContent => ({
  type: "paragraph",
  content: [{ type: "text", text }],
});
const li = (...content: JSONContent[]): JSONContent => ({
  type: "listItem",
  content,
});
const list = (type: string, start: number, ...content: JSONContent[]) => ({
  type,
  ...(start !== 1 && { attrs: { start } }),
  content,
});
const ul = (...items: JSONContent[]) => list("bulletList", 1, ...items);
const ol = (...items: JSONContent[]) => list("orderedList", 1, ...items);
const doc = (...content: JSONContent[]): JSONContent => ({
  type: "doc",
  content,
});

const lines = (text: string) =>
  richBlocksToText(tiptapToRichBlocks(markdownToTiptap(text)));

function resumeWith(value: JSONContent): Resume {
  return {
    ...SEED_RESUME,
    sections: SEED_RESUME.sections.map((section) =>
      section.type !== "summary"
        ? section
        : {
            ...section,
            entries: section.entries.map((entry) => ({
              ...entry,
              fields: {
                ...entry.fields,
                body: { kind: "richtext" as const, value },
              },
            })),
          },
    ),
  };
}

function summaryOf(resume: Resume): JSONContent | undefined {
  const field = resume.sections.find((one) => one.type === "summary")
    ?.entries[0]?.fields.body;
  return field?.kind === "richtext" ? field.value : undefined;
}

/** Reads a text through the Markdown of the code view. */
async function readInCode(body: string) {
  const text = resumeToCodeText(resumeWith(doc(p("OLD"))), "markdown");
  const edit = await applyCodeText({
    resume: SEED_RESUME,
    text: text.replace("OLD", () => body),
    format: "markdown",
  });
  return richBlocksToText(tiptapToRichBlocks(summaryOf(edit.resume)));
}

describe("the Markdown of a list", () => {
  it("starts a sub-list where the text of its item starts", () => {
    const value = doc(
      list(
        "orderedList",
        9,
        li(p("Nine"), ul(li(p("a")))),
        li(p("Ten"), ul(li(p("b"), ol(li(p("c")))))),
      ),
    );
    expect(tiptapToMarkdown(value)).toBe(
      "9. Nine\n   - a\n10. Ten\n    - b\n      1. c",
    );
    expect(markdownToTiptap(tiptapToMarkdown(value))).toEqual(value);
  });

  it("writes a second paragraph under a free line", () => {
    const value = doc(
      ul(li(p("One"), p("More"), ul(li(p("a")))), li(p("Two"))),
    );
    expect(tiptapToMarkdown(value)).toBe("- One\n\n  More\n  - a\n- Two");
    expect(markdownToTiptap(tiptapToMarkdown(value))).toEqual(value);
  });

  it("writes an item with no text as its sign alone", () => {
    const empty: JSONContent = { type: "paragraph" };
    const value = doc(ul(li(p("One")), li(empty, ul(li(p("a"))))));
    expect(tiptapToMarkdown(value)).toBe("- One\n-\n  - a");
    expect(markdownToTiptap(tiptapToMarkdown(value))).toEqual(value);
  });

  it("does not take the text of an old item for a list", () => {
    expect(markdownToTiptap("- - a\n- 1. b")).toEqual(
      doc(ul(li(p("- a")), li(p("1. b")))),
    );
    expect(markdownToTiptap("-\n\n- a")).toEqual(doc(p("-"), ul(li(p("a")))));
  });
});

describe.each([
  ["a field", async (text: string) => lines(text)],
  ["the code view", readInCode],
] as const)("the lists of other programs in %s", (_name, read) => {
  it.each([
    ["two spaces", "- a\n  - b\n    - c\n- d"],
    ["four spaces", "- a\n    - b\n        - c\n- d"],
    ["tabs", "- a\n\t- b\n\t\t- c\n- d"],
  ])("reads %s", async (_indent, text) => {
    expect(await read(text)).toEqual(["- a", "  - b", "    - c", "- d"]);
  });

  it("reads three and four spaces under a number", async () => {
    expect(await read("9. a\n   - b\n10. c\n    - d")).toEqual([
      "9. a",
      "  - b",
      "10. c",
      "  - d",
    ]);
  });

  it("keeps a list with no indent flat", async () => {
    expect(await read("- a\n- b\n\n1. c\n2. d")).toEqual([
      "- a",
      "- b",
      "1. c",
      "2. d",
    ]);
  });
});

/** A repeatable random number from 0 up to 1. */
function randomFrom(seed: number) {
  let state = seed;
  return () => {
    state = (state * 1103515245 + 12345) % 2147483648;
    return state / 2147483648;
  };
}

function randomDoc(seed: number): JSONContent {
  const random = randomFrom(seed);
  const pick = (count: number) => Math.floor(random() * count);
  const texts = ["word", "- dash", "2. two", "-", "# x", "a *b* [c]", "+ d"];
  const text = () => p(`${texts[pick(texts.length)]}`);
  const item = (level: number): JSONContent => {
    const rest = Array.from({ length: pick(3) }, () =>
      level < 4 && pick(3) > 0 ? anyList(level + 1) : text(),
    );
    const isBare = pick(5) === 0 && String(rest[0]?.type).endsWith("List");
    return li(isBare ? { type: "paragraph" } : text(), ...rest);
  };
  const anyList = (level: number): JSONContent => {
    const items = Array.from({ length: 1 + pick(3) }, () => item(level));
    if (pick(2) === 0) return list("bulletList", 1, ...items);
    return list("orderedList", [0, 1, 1, 9][pick(4)], ...items);
  };
  return doc(
    ...Array.from({ length: 1 + pick(4) }, () =>
      pick(3) === 0 ? text() : anyList(1),
    ),
  );
}

describe("any list", () => {
  const seeds = Array.from({ length: 300 }, (_, index) => index + 1);

  it("reads back from the text of a field", () => {
    for (const seed of seeds) {
      const value = randomDoc(seed);
      expect(markdownToTiptap(tiptapToMarkdown(value)), `${seed}`).toEqual(
        value,
      );
    }
  });

  it("reads back from the code view", async () => {
    for (const seed of seeds) {
      const resume = resumeWith(randomDoc(seed));
      const text = resumeToCodeText(resume, "markdown").replace(
        "Acme Corp",
        "Acme",
      );
      const edit = await applyCodeText({ resume, text, format: "markdown" });
      expect(summaryOf(edit.resume), `${seed}\n${text.slice(0, 900)}`).toEqual(
        summaryOf(resume),
      );
    }
  });
});
