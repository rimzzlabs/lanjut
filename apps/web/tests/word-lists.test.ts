// @vitest-environment happy-dom
import { readFileSync } from "node:fs";
import { tiptapToRichBlocks } from "@lanjut/resume/rich-content";
import { richBlocksToText } from "@lanjut/resume/rich-rows";
import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { Editor, type Extensions, type JSONContent } from "@tiptap/core";
import { describe, expect, it } from "vitest";
import { buildPageTextExtensions } from "@/components/editor/page-text/page-text-extensions";
import { buildRichTextExtensions } from "@/components/editor/rich-text/rich-text-extensions";
import { wordListsToHtml } from "@/lib/word-lists";

function fixture(name: string): string {
  return readFileSync(`${import.meta.dirname}/fixtures/paste/${name}`, "utf8");
}

/** Copied from Word 16.0.17628 and LibreOffice Writer 7.6.2.1. */
const WORD = fixture("word.html");
const WRITER = fixture("writer.html");
const WRITER_ON_THE_WEB: JSONContent = JSON.parse(fixture("writer.web.json"));

const FORM = buildRichTextExtensions(PROSE_FEATURES);
const PAGE = buildPageTextExtensions();
const NO_LISTS = buildRichTextExtensions(["bold", "italic", "link"]);

function editorOf(extensions: Extensions): Editor {
  return new Editor({ element: document.createElement("div"), extensions });
}

function paste(html: string, extensions = FORM): JSONContent {
  const editor = editorOf(extensions);
  editor.view.pasteHTML(html);
  const doc = editor.getJSON();
  editor.destroy();
  return doc;
}

type Row = readonly [
  kind: "text" | "dot" | "number",
  level: number,
  start: number,
  words: string,
];

function wordsOf(node: JSONContent | undefined): string {
  return node?.text ?? (node?.content ?? []).map(wordsOf).join("");
}

function rowsOf(nodes: JSONContent[] = [], level = 0): Row[] {
  return nodes.flatMap((node): Row[] => {
    if (node.type === "paragraph") return [["text", level, 1, wordsOf(node)]];
    const kind = node.type === "bulletList" ? "dot" : "number";
    return (node.content ?? []).flatMap((item, index): Row[] => {
      const [first, ...rest] = item.content ?? [];
      const start = index === 0 ? (node.attrs?.start ?? 1) : 1;
      return [
        [kind, level + 1, start, wordsOf(first)],
        ...rowsOf(rest, level + 1),
      ];
    });
  });
}

const rows = (html: string, extensions = FORM) =>
  rowsOf(paste(html, extensions).content);

/** An item in the form that Word writes. */
function item(level: number, font: string, marker: string, words: string) {
  return `<p class=MsoListParagraph style='margin-left:36.0pt;mso-list:l0 level${level}\nlfo1'><![if !supportLists]><span style='font-family:${font}'><span style='mso-list:Ignore'>${marker}<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp; </span></span></span><![endif]>${words}<o:p></o:p></p>\n`;
}

const dot = (level: number, words: string) => item(level, "Symbol", "·", words);
const number = (level: number, marker: string, words: string) =>
  item(level, "Calibri", marker, words);

const FIXTURE_ROWS: Row[] = [
  ["text", 0, 1, "Marmalade harbour notes"],
  ["dot", 1, 1, "Sorted forty lanterns"],
  ["dot", 1, 1, "Wrote a quiet report"],
  ["dot", 1, 1, "Read the tide table daily"],
  ["text", 0, 1, "A plain line between two lists."],
  ["number", 1, 1, "Count the boats"],
  ["number", 1, 1, "Name the boats"],
  ["text", 0, 1, "Another plain line."],
  ["dot", 1, 1, "Paint"],
  ["dot", 2, 1, "Blue paint"],
  ["dot", 3, 1, "Dark blue paint"],
  ["dot", 1, 1, "Ropes"],
  ["text", 0, 1, "A line before the outline."],
  ["number", 1, 1, "Open the gate"],
  ["number", 2, 1, "Lift the latch"],
  ["number", 3, 1, "Oil the hinge"],
  ["number", 1, 1, "Close the gate"],
  ["text", 0, 1, "A line before the third step."],
  ["number", 1, 3, "Third step"],
  ["number", 1, 1, "Fourth step"],
  ["text", 0, 1, "- not a list, only a dash"],
  ["text", 0, 1, "1. not a list, only a number"],
  ["text", 0, 1, "The last plain line."],
];

describe("a real copy", () => {
  it("keeps the lists of Writer as they were", () => {
    expect(wordListsToHtml(WRITER)).toBe(WRITER);
    expect(paste(WRITER)).toEqual(WRITER_ON_THE_WEB);
  });

  it("makes of Word what it makes of Writer", () => {
    const word = paste(WORD).content ?? [];
    const writer = WRITER_ON_THE_WEB.content ?? [];
    // Only Word has the outline, which is two blocks.
    const outline = word.findIndex(
      (node) => wordsOf(node) === "A line before the outline.",
    );
    expect(word.toSpliced(outline, 2)).toEqual(writer);
    expect(rows(WORD)).toEqual(FIXTURE_ROWS);
  });

  it("gives the page and the letter the same document as the form", () => {
    expect(paste(WORD, PAGE)).toEqual(paste(WORD));
  });

  it("gives a field without lists plain paragraphs with no sign", () => {
    expect(rows(WORD, NO_LISTS)).toEqual(
      FIXTURE_ROWS.map((row) => ["text", 0, 1, row[3]]),
    );
  });

  it("prints the levels and the first number of the list in Word", () => {
    for (const extensions of [FORM, PAGE]) {
      const lines = richBlocksToText(
        tiptapToRichBlocks(paste(WORD, extensions)),
      );
      expect(lines.slice(8, 12)).toEqual([
        "- Paint",
        "  - Blue paint",
        "    - Dark blue paint",
        "- Ropes",
      ]);
      expect(lines.slice(13, 20)).toEqual([
        "1. Open the gate",
        "  1. Lift the latch",
        "    1. Oil the hinge",
        "2. Close the gate",
        "A line before the third step.",
        "3. Third step",
        "4. Fourth step",
      ]);
    }
  });

  it("goes back in one undo step", () => {
    const editor = editorOf(FORM);
    const before = editor.getJSON();
    editor.view.pasteHTML(WORD);
    expect(editor.getJSON()).not.toEqual(before);
    editor.commands.undo();
    expect(editor.getJSON()).toEqual(before);
    editor.destroy();
  });
});

describe("an item of Word", () => {
  it("is a dot or a number by its sign and its font", () => {
    const cases: [string, string, Row[0]][] = [
      ["Wingdings", "Ø", "dot"],
      ["Wingdings", "v", "dot"],
      ["Symbol", "·", "dot"],
      ['"Courier New"', "o", "dot"],
      ["Calibri", "–", "dot"],
      ["Calibri", "<img src=x>", "dot"],
      ["Calibri", "(1)", "number"],
      ["Calibri", "a)", "number"],
      ["Calibri", "iv.", "number"],
      ["SimSun", "一、", "number"],
    ];
    for (const [font, sign, kind] of cases) {
      expect(rows(item(1, font, sign, "words")), sign).toEqual([
        [kind, 1, 1, "words"],
      ]);
    }
  });

  it("reads the form with a real comment, as Word for Mac writes it", () => {
    const html = dot(1, "a")
      .replace("<![if !supportLists]>", "<!--[if !supportLists]-->")
      .replace("<![endif]>", "<!--[endif]-->");
    expect(rows(html)).toEqual([["dot", 1, 1, "a"]]);
  });

  it("counts only the lists that are there", () => {
    const html = [
      number(2, "2.3.", "a"),
      number(2, "2.4.", "b"),
      number(1, "3.", "c"),
      dot(3, "d"),
      dot(3, "e"),
      dot(1, "f"),
    ];
    expect(rows(html.join(""))).toEqual([
      ["number", 1, 3, "a"],
      ["number", 1, 1, "b"],
      ["number", 1, 3, "c"],
      ["dot", 2, 1, "d"],
      ["dot", 2, 1, "e"],
      ["dot", 1, 1, "f"],
    ]);
  });

  it("starts a new list when the dots become numbers", () => {
    const html = dot(1, "a") + number(1, "1.", "b") + number(1, "2.", "c");
    expect(paste(html).content?.map((node) => node.type)).toEqual([
      "bulletList",
      "orderedList",
    ]);
  });

  it("joins two numbered lists with nothing between", () => {
    const html =
      number(1, "1.", "a") + number(1, "1.", "b").replace("l0", "l7");
    expect(paste(html).content).toHaveLength(1);
  });

  it("starts a new list with its own number after a paragraph", () => {
    const html = `${number(1, "1.", "a")}<p>b</p>${number(1, "2.", "c")}`;
    expect(rows(html)).toEqual([
      ["number", 1, 1, "a"],
      ["text", 0, 1, "b"],
      ["number", 1, 2, "c"],
    ]);
  });

  it("keeps the bold words and the links", () => {
    const html = dot(1, '<b>one</b> <a href="https://example.com/">two</a>');
    const runs =
      paste(html).content?.[0]?.content?.[0]?.content?.[0]?.content ?? [];
    expect(runs.map((run) => [run.text, run.marks?.[0]?.type])).toEqual([
      ["one", "bold"],
      [" ", undefined],
      ["two", "link"],
    ]);
  });
});

describe("other HTML", () => {
  it("stays a paragraph with no mark of Word", () => {
    for (const words of ["· one", "- one", "1. one", "o one"]) {
      const html = `<p class=MsoNormal style='mso-list:none'>${words}</p>`;
      expect(wordListsToHtml(html)).toBe(html);
      expect(rows(html)).toEqual([["text", 0, 1, words]]);
    }
  });

  it("comes back unchanged from Google Docs and Word Online", () => {
    const docs =
      '<b style="font-weight:normal;" id="docs-internal-guid-1"><ul><li dir="ltr" style="list-style-type:disc" aria-level="1"><p dir="ltr"><span style="font-weight:700">a</span></p></li><ul><li aria-level="2"><p>b</p></li></ul></ul></b>';
    const online =
      '<div class="ListContainerWrapper"><ul class="BulletListStyle1" role="list"><li data-leveltext="" data-font="Symbol" data-listid="1" data-aria-level="1"><p class="Paragraph"><span class="TextRun">a</span></p></li></ul></div>';
    expect(wordListsToHtml(docs)).toBe(docs);
    expect(wordListsToHtml(online)).toBe(online);
    expect(rows(online)).toEqual([["dot", 1, 1, "a"]]);
  });

  it("keeps the first number of a real list", () => {
    const html = '<ol start="3">\n<li>a</li>\n<li>b</li>\n</ol>';
    expect(rows(html)[0]).toEqual(["number", 1, 3, "a"]);
  });

  it("ignores the marks of Word inside a real list", () => {
    const page = `<ul type=disc><li class=MsoNormal style='mso-list:l0 level1 lfo1'>a</li><li>${number(2, "4.", "b")}</li></ul>`;
    expect(rows(page)).toEqual([
      ["dot", 1, 1, "a"],
      ["dot", 1, 1, "b"],
    ]);
  });

  it("keeps the words after a broken item", () => {
    const html =
      "<p style='mso-list:l0 level1 lfo1'><span style='mso-list:Ignore'>1.<p>words</p>";
    expect(rows(html).at(-1)).toEqual(["text", 0, 1, "words"]);
  });

  it("reads many items and levels that Word does not have", () => {
    const items = Array.from({ length: 500 }, (_, index) =>
      dot(index + 1, "a"),
    );
    const last = number(4294967295, "99999999999999999999999.", "b");
    const html = wordListsToHtml(items.join("") + last);
    expect(html.match(/<li>/g)).toHaveLength(501);
    expect(html).not.toContain("start=");
  });
});
