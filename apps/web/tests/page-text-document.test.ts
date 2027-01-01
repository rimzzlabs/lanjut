import { O } from "@mobily/ts-belt";
import { getSchema, type JSONContent } from "@tiptap/core";
import { AllSelection, EditorState, TextSelection } from "@tiptap/pm/state";
import { describe, expect, it } from "vitest";
import { buildPageTextExtensions } from "@/components/editor/page-text/page-text-extensions";
import {
  PlaceholderMarks,
  placeholderSelection,
} from "@/components/letter/editor/placeholder-marks";
import {
  caretInEmptyText,
  hasSelectedText,
  pointPosition,
  rangeSelection,
  showStored,
  unprintedSpaces,
} from "@/lib/page-text-document";

const schema = getSchema(buildPageTextExtensions());

const text = (value: string, ...marks: string[]): JSONContent => ({
  type: "text",
  text: value,
  ...(marks.length > 0 && { marks: marks.map((type) => ({ type })) }),
});
const paragraph = (...content: JSONContent[]): JSONContent => ({
  type: "paragraph",
  content,
});
const list = (...items: JSONContent[]): JSONContent => ({
  type: "bulletList",
  content: items.map((content) => ({ type: "listItem", content: [content] })),
});
const json = (...content: JSONContent[]): JSONContent => ({
  type: "doc",
  content,
});
const parse = (value: JSONContent) => schema.nodeFromJSON(value);

describe("pointPosition", () => {
  const doc = parse(
    json(
      paragraph(text("Hello "), text("bold", "bold")),
      list(paragraph(text("one")), paragraph(text("two"))),
    ),
  );
  const before = (line: number, offset: number) => {
    const $pos = doc.resolve(pointPosition(doc, { line, offset }));
    return [$pos.parent.textContent, $pos.parentOffset];
  };

  it("finds a character through runs and list items", () => {
    expect(before(0, 0)).toEqual(["Hello bold", 0]);
    expect(before(0, 8)).toEqual(["Hello bold", 8]);
    expect(before(1, 3)).toEqual(["one", 3]);
    expect(before(2, 0)).toEqual(["two", 0]);
    expect(before(2, 2)).toEqual(["two", 2]);
  });

  it("stays in the text for a place that is not there", () => {
    expect(before(0, 99)).toEqual(["Hello bold", 10]);
    expect(before(9, 0)).toEqual(["two", 3]);
  });

  it("keeps the direction of a selection", () => {
    const selection = rangeSelection(doc, {
      anchor: { line: 1, offset: 2 },
      head: { line: 0, offset: 1 },
    });
    expect(selection.anchor).toBeGreaterThan(selection.head);
    expect(selection.empty).toBe(false);
  });
});

describe("unprintedSpaces", () => {
  const spans = (value: JSONContent) => {
    const doc = parse(value);
    return unprintedSpaces(doc).map((span) => [
      span.from,
      doc.textBetween(span.from, span.to),
    ]);
  };

  it("finds the spaces that a browser leaves out", () => {
    expect(spans(json(paragraph(text("  One.  Two   three "))))).toEqual([
      [1, "  "],
      [8, " "],
      [13, "  "],
    ]);
  });

  it("counts a space across two runs, and starts again on each line", () => {
    const value = json(
      paragraph(text("a ", "bold"), text(" b")),
      list(paragraph(text(" c"))),
    );
    expect(spans(value).map(([, space]) => space)).toEqual([" ", " "]);
    expect(spans(json(paragraph(text("a b"))))).toEqual([]);
  });
});

describe("a text with all of it selected", () => {
  const allSelected = (value: JSONContent) => {
    const state = EditorState.create({ doc: parse(value) });
    return state.apply(state.tr.setSelection(new AllSelection(state.doc)));
  };

  it("counts as selected text only while it has characters", () => {
    expect(hasSelectedText(allSelected(json(paragraph(text("a")))))).toBe(true);
    expect(hasSelectedText(allSelected(json(paragraph())))).toBe(false);
    expect(hasSelectedText(allSelected(json(list(paragraph()))))).toBe(false);
    const caret = EditorState.create({
      doc: parse(json(paragraph(text("a")))),
    });
    expect(hasSelectedText(caret)).toBe(false);
  });

  it("gets a caret once it is empty", () => {
    for (const value of [json(paragraph()), json(list(paragraph()))]) {
      const { selection } = O.getExn(caretInEmptyText(allSelected(value)));
      expect(selection).toBeInstanceOf(TextSelection);
      expect(selection.empty).toBe(true);
    }
  });

  it("keeps the selection while there is text, and a caret that is there", () => {
    const full = allSelected(json(paragraph(text("a"))));
    expect(O.isNone(caretInEmptyText(full))).toBe(true);
    const settled = allSelected(json(paragraph())).apply(
      O.getExn(caretInEmptyText(allSelected(json(paragraph())))),
    );
    expect(O.isNone(caretInEmptyText(settled))).toBe(true);
  });
});

describe("showStored", () => {
  const stateOf = (value: JSONContent) =>
    EditorState.create({ doc: parse(value) });

  it("changes nothing when the text is the same", () => {
    const value = json(paragraph(text("Same")));
    expect(O.isNone(showStored({ state: stateOf(value), value }))).toBe(true);
  });

  it("puts the caret where the text changed", () => {
    const state = stateOf(json(paragraph(text("One big three"))));
    const value = json(paragraph(text("One three")));
    const change = O.getExn(showStored({ state, value }));
    expect(change.doc.toJSON()).toEqual(parse(value).toJSON());
    expect(change.selection.from).toBe(5);
    expect(change.getMeta("preventUpdate")).toBe(true);
  });

  it("reads back exactly for repeated letters, marks, and lists", () => {
    const texts = [
      json(paragraph(text("aaa"))),
      json(paragraph(text("aaaaa"))),
      json(paragraph(text("aa"), text("a", "bold"))),
      json(paragraph()),
      json(list(paragraph(text("aaa")), paragraph(text("aa")))),
      json(paragraph(text("aa")), list(paragraph(text("aaa")))),
      json(list(paragraph(text("aaa")), paragraph())),
    ];
    for (const from of texts) {
      for (const value of texts) {
        const state = stateOf(from);
        const change = O.getWithDefault(showStored({ state, value }), state.tr);
        expect(change.doc.toJSON()).toEqual(parse(value).toJSON());
        expect(change.selection).toBeInstanceOf(TextSelection);
      }
    }
  });

  it("leaves the editor alone for a text that it cannot hold", () => {
    const state = stateOf(json(paragraph(text("Kept"))));
    const table = json({ type: "table" });
    expect(O.isNone(showStored({ state, value: table }))).toBe(true);
    expect(O.isNone(showStored({ state, value: json() }))).toBe(true);
  });
});

describe("a placeholder of a letter in the editor", () => {
  const doc = parse(
    json(
      paragraph(text("Hello")),
      paragraph(text("At ["), text("Comp", "bold"), text("any] now")),
    ),
  );
  const at = (offset: number) =>
    TextSelection.create(doc, pointPosition(doc, { line: 1, offset }));
  const picked = (selection: ReturnType<typeof at>) => {
    const { from, to } = placeholderSelection(selection);
    return doc.textBetween(from, to);
  };

  it("is selected whole by a caret in it, and by no caret beside it", () => {
    expect(picked(at(6))).toBe("[Company]");
    expect([3, 12, 14].map((offset) => picked(at(offset)))).toEqual([
      "",
      "",
      "",
    ]);
  });

  it("leaves a selection of the person as it is", () => {
    const { from } = at(5);
    expect(picked(TextSelection.create(doc, from, from + 2))).toBe("om");
  });

  it("adds no node and no mark to the text", () => {
    const names = (extensions: Parameters<typeof getSchema>[0]) => {
      const { nodes, marks } = getSchema(extensions);
      return [Object.keys(nodes), Object.keys(marks)];
    };
    expect(names(buildPageTextExtensions([PlaceholderMarks]))).toEqual(
      names(buildPageTextExtensions()),
    );
  });
});
