// @vitest-environment happy-dom
import en from "@lanjut/i18n/messages/en.json";
import {
  markdownToTiptap,
  tiptapToMarkdown,
} from "@lanjut/resume/interchange/markdown";
import { PROSE_FEATURES } from "@lanjut/resume/schema-registry";
import { Sheet, SheetContent, SheetTitle } from "@lanjut/ui/components/sheet";
import type { Editor, JSONContent } from "@tiptap/core";
import { act, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { IntlProvider } from "use-intl";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { RichTextEditor } from "@/components/editor/rich-text/rich-text-editor";

vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);

const container = document.createElement("div");
let root = createRoot(container);
let text = "";

beforeEach(() => {
  document.body.append(container);
  root = createRoot(container);
});

afterEach(() => act(() => root.unmount()));

function textBox(): HTMLElement & { editor: Editor } {
  const box = document.querySelector(".tiptap-content");
  if (!box) throw new Error("No text field.");
  return box as HTMLElement & { editor: Editor };
}

/** Shows the field with the caret at the end of the line that reads `line`. */
function open(
  markdown: string,
  line: string,
  around: (field: ReactNode) => ReactNode = (field) => field,
) {
  text = markdown;
  const field = (
    <RichTextEditor
      value={markdownToTiptap(markdown)}
      features={PROSE_FEATURES}
      onChange={(value: JSONContent) => {
        text = tiptapToMarkdown(value);
      }}
    />
  );
  act(() =>
    root.render(
      <IntlProvider locale="en" messages={en} timeZone="UTC">
        {around(field)}
      </IntlProvider>,
    ),
  );
  const { editor } = textBox();
  editor.state.doc.descendants((node, pos) => {
    if (node.isText && node.text === line) {
      editor.commands.setTextSelection(pos + line.length);
    }
  });
}

/** Presses a key. True when the browser still does its own action with it. */
function press(key: string, init: KeyboardEventInit = {}): boolean {
  const event = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  act(() => {
    textBox().dispatchEvent(event);
  });
  return !event.defaultPrevented;
}

const LIST = "- A\n- B\n- C";
const SUB = "- A\n  - B\n- C";

describe("Tab in a long text field", () => {
  it("changes the level of an item in a list", () => {
    open(LIST, "B");
    expect(press("Tab")).toBe(false);
    expect(text).toBe(SUB);
    expect(press("Tab", { shiftKey: true })).toBe(false);
    expect(text).toBe(LIST);
  });

  it("leaves the field after Escape, and the text stays", () => {
    open(LIST, "B");
    press("Escape");
    expect(press("Tab")).toBe(true);
    expect(text).toBe(LIST);
  });

  it("goes back from the field after Escape with Shift", () => {
    open(SUB, "B");
    press("Escape");
    press("Shift", { shiftKey: true });
    expect(press("Tab", { shiftKey: true })).toBe(true);
    expect(text).toBe(SUB);
  });

  it("changes the level again after any other key", () => {
    open(LIST, "B");
    press("Escape");
    press("ArrowRight");
    expect(press("Tab")).toBe(false);
    expect(text).toBe(SUB);
  });

  it("leaves only once for one Escape", () => {
    open(LIST, "B");
    press("Escape");
    press("Tab");
    expect(press("Tab")).toBe(false);
    expect(text).toBe(SUB);
  });

  it("does not count an Escape that ends an input method", () => {
    open(LIST, "B");
    press("Escape", { isComposing: true });
    expect(press("Tab")).toBe(false);
    expect(text).toBe(SUB);
  });

  it("leaves from a text outside a list without Escape", () => {
    open("Words", "Words");
    expect(press("Tab")).toBe(true);
    expect(text).toBe("Words");
  });
});

describe("Escape in a long text field", () => {
  it("still closes the sheet around the field", () => {
    const onOpenChange = vi.fn();
    open(LIST, "B", (field) => (
      <Sheet open onOpenChange={onOpenChange}>
        <SheetContent>
          <SheetTitle>Sheet</SheetTitle>
          {field}
        </SheetContent>
      </Sheet>
    ));
    press("Escape");
    expect(onOpenChange).toHaveBeenCalledOnce();
    expect(onOpenChange.mock.calls[0][0]).toBe(false);
  });
});
