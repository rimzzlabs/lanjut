import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "../src/interchange/markdown";
import { tiptapToRichBlocks } from "../src/rich-content";
import { richBlocksToText } from "../src/rich-rows";

interface Example {
  name: string;
  document: JSONContent;
  txt: string;
  markdown: string;
}

// The desktop app tests the same file, so both apps give the same text.
const EXAMPLES: ReadonlyArray<Example> = JSON.parse(
  readFileSync(
    join(import.meta.dirname, "fixtures/nested-examples.json"),
    "utf8",
  ),
);

describe.each(EXAMPLES)("example $name of a list with levels", (example) => {
  it("gives the .txt text", () => {
    const lines = richBlocksToText(tiptapToRichBlocks(example.document));
    expect(lines.join("\n")).toBe(example.txt);
  });

  it("gives the Markdown and reads it back", () => {
    expect(tiptapToMarkdown(example.document)).toBe(example.markdown);
    expect(markdownToTiptap(example.markdown)).toEqual(example.document);
  });
});
