import { tiptapToRichBlocks } from "@lanjut/resume/rich-content";
import { SEED_RESUME } from "@lanjut/resume/seed";
import type { JSONContent } from "@tiptap/core";
import { Packer } from "docx";
import JSZip from "jszip";
import { describe, expect, it } from "vitest";
import { buildAwalDocx } from "@/components/editor/docx/resume-to-docx";
import { resumeToPreview } from "@/components/editor/resume-to-preview";

const p = (text: string): JSONContent => ({
  type: "paragraph",
  content: [{ type: "text", text }],
});
const li = (...content: JSONContent[]): JSONContent => ({
  type: "listItem",
  content,
});
const ul = (...content: JSONContent[]): JSONContent => ({
  type: "bulletList",
  content,
});
const ol = (start: number, ...content: JSONContent[]): JSONContent => ({
  type: "orderedList",
  attrs: { start },
  content,
});

interface WordLine {
  text: string;
  level?: number;
  left?: number;
  sign?: string;
  start?: number;
}

/** The first group of a match, or nothing. */
function found(text: string, pattern: RegExp): string | undefined {
  return pattern.exec(text)?.[1];
}

/** Each line of the summary, with the numbering that Word reads for it. */
async function wordLines(
  ...content: JSONContent[]
): Promise<ReadonlyArray<WordLine>> {
  const preview = {
    ...resumeToPreview(SEED_RESUME),
    summary: tiptapToRichBlocks({ type: "doc", content }),
  };
  const zip = await JSZip.loadAsync(
    await Packer.toBuffer(buildAwalDocx(preview)),
  );
  const read = (name: string) =>
    zip.file(`word/${name}.xml`)?.async("string") ?? "";
  const [document, numbering] = [
    await read("document"),
    await read("numbering"),
  ];
  const levelOf = (id: string, level: string) => {
    const num = found(
      numbering,
      new RegExp(`<w:num w:numId="${id}"[^>]*>(.*?)</w:num>`),
    );
    const abstractId = found(num ?? "", /<w:abstractNumId w:val="(\d+)"/);
    const abstract = found(
      numbering,
      new RegExp(
        `<w:abstractNum w:abstractNumId="${abstractId}"[^>]*>(.*?)</w:abstractNum>`,
      ),
    );
    return found(
      abstract ?? "",
      new RegExp(`<w:lvl w:ilvl="${level}"[^>]*>(.*?)</w:lvl>`),
    );
  };
  const paragraphs = document.match(/<w:p>.*?<\/w:p>/g) ?? [];
  const texts = paragraphs.map((xml): WordLine => {
    const text = xml.replace(/<[^>]+>/g, "");
    const level = found(xml, /<w:ilvl w:val="(\d+)"/);
    const id = found(xml, /<w:numId w:val="(\d+)"/);
    const own = found(xml, /<w:ind w:left="(\d+)"/);
    if (level === undefined || id === undefined) {
      return { text, ...(own && { left: Number(own) }) };
    }
    const shape = levelOf(id, level) ?? "";
    return {
      text,
      level: Number(level),
      left: Number(found(shape, /<w:ind w:left="(\d+)"/)),
      sign: found(shape, /<w:lvlText w:val="([^"]*)"/),
      start: Number(found(shape, /<w:start w:val="(\d+)"/)),
    };
  });
  const from = texts.findIndex((line) => line.text === "SUMMARY");
  const to = texts.findIndex((line) => line.text === "EXPERIENCE");
  return texts.slice(from + 1, to);
}

describe("the lists of a Word file", () => {
  it("writes real levels, and the indent stops at the third one", async () => {
    const lines = await wordLines(
      ul(li(p("A"), ul(li(p("B"), ul(li(p("C"), ul(li(p("D"))))))))),
    );
    expect(lines).toEqual([
      { text: "A", level: 0, left: 720, sign: "●", start: 1 },
      { text: "B", level: 1, left: 1080, sign: "●", start: 1 },
      { text: "C", level: 2, left: 1440, sign: "●", start: 1 },
      { text: "D", level: 3, left: 1440, sign: "●", start: 1 },
    ]);
  });

  it("writes real numbers from the first number of the list", async () => {
    const [first, second] = await wordLines(ol(3, li(p("C")), li(p("D"))));
    expect(first).toEqual({
      text: "C",
      level: 0,
      left: 720,
      sign: "%1.",
      start: 3,
    });
    expect(second).toMatchObject({ sign: "%1.", start: 3 });
  });

  it("starts each sub-list from its own first number", async () => {
    const lines = await wordLines(
      ol(1, li(p("A"), ol(1, li(p("a")))), li(p("B"), ol(5, li(p("b"))))),
    );
    expect(lines.map((line) => [line.text, line.sign, line.start])).toEqual([
      ["A", "%1.", 1],
      ["a", "%2.", 1],
      ["B", "%1.", 1],
      ["b", "%2.", 5],
    ]);
  });

  it("indents a second paragraph with no sign", async () => {
    const lines = await wordLines(ul(li(p("A"), p("more"))));
    expect(lines[1]).toEqual({ text: "more", left: 720 });
  });

  it("holds a list that is deeper than Word can go", async () => {
    const deep = Array.from({ length: 14 }).reduce<JSONContent>(
      (inside, _, index) => ul(li(p(`L${index}`), inside)),
      ul(li(p("end"))),
    );
    const lines = await wordLines(deep);
    expect(lines).toHaveLength(15);
    expect(lines.at(-1)?.level).toBe(8);
  });
});
