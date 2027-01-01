// @vitest-environment happy-dom
import { markdownToTiptap } from "@lanjut/resume/interchange/markdown";
import { tiptapToRichBlocks } from "@lanjut/resume/rich-content";
import { Editor } from "@tiptap/core";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { buildPageTextExtensions } from "@/components/editor/page-text/page-text-extensions";
import { selectedRange } from "@/components/editor/page-text/page-text-range";
import {
  RichBlocks,
  TextListMarkersContext,
} from "@/components/editor/resume-rich-text";
import { measureLetter } from "@/components/letter/letter-measure";
import { rangeSelection } from "@/lib/page-text-document";
import { printedText } from "@/lib/page-text-print";

const THREE = "- A\n  - B\n    - C\n      - D\n- E";
const MIXED = "3. A\n\n   more\n   - B\n4. C";

function draw(markdown: string): HTMLElement {
  const blocks = tiptapToRichBlocks(markdownToTiptap(markdown));
  const box = document.createElement("div");
  box.innerHTML = renderToStaticMarkup(<RichBlocks blocks={blocks} />);
  document.body.replaceChildren(box);
  return box;
}

/** The tags of a box with their texts, without the paragraph of a lone line. */
function outline(node: Element): string {
  const children = Array.from(node.children);
  const isLone = children.length === 1 && children[0].tagName === "P";
  if (isLone || children.length === 0) return node.textContent ?? "";
  return children
    .map((child) => {
      const start = child.getAttribute("start");
      return `<${child.tagName}${start ? ` ${start}` : ""}>${outline(child)}`;
    })
    .join("");
}

afterEach(() => vi.restoreAllMocks());

describe("a list with levels on the page", () => {
  it("is a list in a list, with no more indent from level 4 on", () => {
    const lists = Array.from(draw(THREE).querySelectorAll("ul"));
    expect(lists).toHaveLength(4);
    expect(lists.map((list) => list.classList.contains("pl-5"))).toEqual([
      true,
      true,
      true,
      false,
    ]);
  });

  it("shows the first number of the editor", () => {
    expect(draw("3. C\n4. D").innerHTML).toContain('start="3"');
    expect(draw("1. C\n2. D").innerHTML).not.toContain("start");
  });

  it("has the elements of the editor, so no line moves when it opens", () => {
    for (const markdown of [THREE, MIXED, "3. A\n4. B"]) {
      const editor = new Editor({
        extensions: buildPageTextExtensions(),
        content: printedText(markdownToTiptap(markdown)),
      });
      expect(outline(editor.view.dom)).toBe(outline(draw(markdown)));
      editor.destroy();
    }
  });

  it("finds the same place in the editor for each line", () => {
    const box = draw(MIXED);
    const editor = new Editor({
      extensions: buildPageTextExtensions(),
      content: printedText(markdownToTiptap(MIXED)),
    });
    const texts = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
    const found: string[] = [];
    for (let node = texts.nextNode(); node; node = texts.nextNode()) {
      window.getSelection()?.setBaseAndExtent(node, 1, node, 1);
      const range = selectedRange(box);
      if (!range || range === "across") throw new Error("No place.");
      const { $from } = rangeSelection(editor.state.doc, range);
      expect($from.parentOffset).toBe(1);
      found.push($from.parent.textContent);
    }
    expect(found).toEqual(["A", "more", "B", "C"]);
    editor.destroy();
  });
});

describe("a list with levels in the PDF", () => {
  const rows = (markdown: string) => {
    const blocks = tiptapToRichBlocks(markdownToTiptap(markdown));
    const box = document.createElement("div");
    box.innerHTML = renderToStaticMarkup(
      <TextListMarkersContext value={true}>
        <RichBlocks blocks={blocks} />
      </TextListMarkersContext>,
    );
    return Array.from(box.querySelectorAll("[data-kept-rows]")).map((group) =>
      Array.from(group.children).map((row) => row.textContent),
    );
  };

  it("writes each sign before its text, in reading order", () => {
    expect(rows(MIXED).flat()).toEqual(["3.A", "more", "•B", "4.C"]);
  });

  it("keeps an item with its first sub-point", () => {
    expect(rows("- A\n  - B\n    - C\n    - D\n  - E")).toEqual([
      ["•A", "•B", "•C"],
      ["•D"],
      ["•E"],
    ]);
  });
});

describe("the sign of an item in the PDF", () => {
  const room = (markdown: string) => {
    const blocks = tiptapToRichBlocks(markdownToTiptap(markdown));
    const box = document.createElement("div");
    box.innerHTML = renderToStaticMarkup(
      <TextListMarkersContext value={true}>
        <RichBlocks blocks={blocks} />
      </TextListMarkersContext>,
    );
    return Array.from(box.querySelectorAll("[data-list-marker]")).map(
      (sign) => [sign.textContent, sign.parentElement?.className],
    );
  };
  // Each box ends 1.25rem after the start of its line: 4.25rem less 3rem.
  const DOT = "w-5 shrink-0 pr-1.5 text-right";
  const NUMBER = "shrink-0 pr-1.5 text-right -ml-12 w-17 whitespace-nowrap";

  it("gives a number room to the left, in a flat list and in one with levels", () => {
    expect(room("9. A\n10. B")).toEqual([
      ["9.", NUMBER],
      ["10.", NUMBER],
    ]);
    expect(room("100. A\n     - B\n     - C")).toEqual([
      ["100.", NUMBER],
      ["•", DOT],
      ["•", DOT],
    ]);
  });

  it("leaves a dot as it is", () => {
    expect(room("- A")).toEqual([["•", DOT]]);
  });
});

describe("the parts of a letter that a page break moves", () => {
  it("gives each item its own height, and the room for its first sub-point", () => {
    const layer = document.createElement("div");
    layer.innerHTML = `<div data-letter-block="body"><div class="letter-body">${
      draw("- A\n  - B\n  - C\n\n  end\n- D").innerHTML
    }</div></div>`;
    document.body.replaceChildren(layer);
    // Each line of text is 20px high, one under the other.
    const lines = ["A", "B", "C", "end", "D"];
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(
      function (this: Element) {
        const inside = lines.flatMap((line, index) =>
          Array.from(this.textContent?.matchAll(/end|[A-D]/g) ?? []).some(
            ([text]) => text === line,
          )
            ? [index]
            : [],
        );
        const top = (inside[0] ?? 0) * 20;
        const height = inside.length * 20;
        return { top, height, bottom: top + height } as DOMRect;
      },
    );
    const units = measureLetter(layer).map((unit) => [
      unit.target,
      unit.top,
      unit.height,
      unit.keep,
    ]);
    expect(units).toEqual([
      [{ body: [0, 0] }, 0, 20, 40],
      [{ body: [0, 0, 1, 0] }, 20, 20, 20],
      [{ body: [0, 0, 1, 1] }, 40, 20, 20],
      [{ body: [0, 0, 2] }, 60, 20, 20],
      [{ body: [0, 1] }, 80, 20, 20],
    ]);
  });
});
