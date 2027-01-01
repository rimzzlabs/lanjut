import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "@lanjut/resume/interchange/markdown";
import { O } from "@mobily/ts-belt";
import { getSchema } from "@tiptap/core";
import { joinBackward } from "@tiptap/pm/commands";
import { splitListItem } from "@tiptap/pm/schema-list";
import { type Command, EditorState, TextSelection } from "@tiptap/pm/state";
import { describe, expect, it } from "vitest";
import { buildPageTextExtensions } from "@/components/editor/page-text/page-text-extensions";
import { moveListLevel, pointPosition } from "@/lib/page-text-document";

const schema = getSchema(buildPageTextExtensions());

/** A text with the caret in a line of it. */
function at(markdown: string, line: number, offset = 1): EditorState {
  const doc = schema.nodeFromJSON(markdownToTiptap(markdown));
  const position = pointPosition(doc, { line, offset });
  return EditorState.create({
    doc,
    selection: TextSelection.create(doc, position),
  });
}

/** The text after a Tab (1) or a Shift+Tab (-1). Null when the caret leaves. */
function tab(state: EditorState, direction: 1 | -1): string | null {
  return O.match(
    moveListLevel(state, direction),
    (change) => tiptapToMarkdown(change.doc.toJSON()),
    () => null,
  );
}

function run(state: EditorState, command: Command): string {
  let next = state;
  command(state, (change) => {
    next = state.apply(change);
  });
  return tiptapToMarkdown(next.doc.toJSON());
}

describe("Tab in a list on the page", () => {
  it("makes a sub-point of the item above", () => {
    expect(tab(at("- A\n- B\n- C", 1), 1)).toBe("- A\n  - B\n- C");
    expect(tab(at("1. A\n   1. B\n2. C", 2), 1)).toBe("1. A\n   1. B\n   2. C");
  });

  it("leaves the text when the item cannot go in", () => {
    expect(tab(at("- A\n- B", 0), 1)).toBeNull();
    expect(tab(at("- A\n  - B", 1), 1)).toBeNull();
    expect(tab(at("Words", 0), 1)).toBeNull();
  });

  it("goes one level up with Shift, and leaves from the first level", () => {
    expect(tab(at("- A\n  - B\n- C", 1), -1)).toBe("- A\n- B\n- C");
    expect(tab(at("- A\n- B", 1), -1)).toBeNull();
    expect(tab(at("Words", 0), -1)).toBeNull();
  });
});

describe("Enter and Backspace in a sub-point", () => {
  it("splits the sub-point at its own level", () => {
    const { listItem } = schema.nodes;
    expect(run(at("- A\n  - Blue", 1, 2), splitListItem(listItem))).toBe(
      "- A\n  - Bl\n  - ue",
    );
  });

  it("joins the start of a sub-point to the one above it", () => {
    const text = run(at("- A\n  - B\n  - C", 2, 0), joinBackward);
    expect(text).toBe("- A\n  - B\n\n    C");
  });
});
