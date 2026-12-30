// @vitest-environment happy-dom
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@lanjut/ui/components/accordion";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { EditorSectionSortableItem } from "@/components/editor/editor-sections/editor-section-sortable-item";
import { SortableList } from "@/components/shared/sortable-list";

vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);

const page: { root?: Root } = {};

beforeEach(() => {
  vi.useFakeTimers();
  const box = document.createElement("div");
  document.body.replaceChildren(box);
  page.root = createRoot(box);
  act(() =>
    page.root?.render(
      <Accordion defaultValue={["skills"]}>
        <SortableList items={["skills"]} onReorder={() => undefined} grabRow>
          <EditorSectionSortableItem id="skills" handleLabel="Reorder section">
            <AccordionItem value="skills">
              <AccordionTrigger>
                <svg aria-hidden="true" />
                Skills
              </AccordionTrigger>
              <button type="button" id="eye">
                Hide
              </button>
              <AccordionContent>
                <input id="field" />
              </AccordionContent>
            </AccordionItem>
          </EditorSectionSortableItem>
        </SortableList>
      </Accordion>,
    ),
  );
});

afterEach(() => {
  // dnd-kit stops clicks on the document until 50ms after a drag.
  act(() => void vi.advanceTimersByTime(60));
  act(() => page.root?.unmount());
  vi.useRealTimers();
});

function find(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
}

const header = () => find("[data-slot=accordion-trigger]");
const grip = () => find("[data-section-grip]");
const isOpen = () => header().getAttribute("aria-expanded") === "true";
const isGrabbing = () => document.documentElement.hasAttribute("data-grabbing");
const isDragging = () => document.querySelector("[data-dragging]") !== null;

function mouse(on: HTMLElement, type: string, y = 0, button = 0) {
  const event = new MouseEvent(type, {
    bubbles: true,
    cancelable: true,
    clientX: 10,
    clientY: y,
    button,
    buttons: type === "mousedown" || type === "mousemove" ? 1 : 0,
  });
  act(() => void on.dispatchEvent(event));
}

function touch(on: HTMLElement, type: string, y: number): boolean {
  const finger = { clientX: 10, clientY: y } as Touch;
  // dnd-kit reads the fingers of a real TouchEvent only.
  const event = new TouchEvent(type, {
    bubbles: true,
    cancelable: true,
    touches: type === "touchend" ? [] : [finger],
    changedTouches: [finger],
  });
  act(() => void on.dispatchEvent(event));
  return event.defaultPrevented;
}

const wait = (ms: number) => act(() => void vi.advanceTimersByTime(ms));

describe("a section row under the mouse", () => {
  it("opens and closes with a click", () => {
    mouse(header(), "mousedown");
    mouse(header(), "mouseup");
    mouse(header(), "click");
    expect(isOpen()).toBe(false);
  });

  it("drags by the header, and the last click does not toggle it", () => {
    mouse(header(), "mousedown");
    mouse(header(), "mousemove", 20);
    expect(isDragging()).toBe(true);
    mouse(header(), "mouseup", 20);
    mouse(header(), "click", 20);
    expect(isDragging()).toBe(false);
    expect(isOpen()).toBe(true);
  });

  it("stays as it is when Escape cancels the drag", () => {
    mouse(header(), "mousedown");
    mouse(header(), "mousemove", 20);
    act(
      () =>
        void document.dispatchEvent(
          new KeyboardEvent("keydown", { code: "Escape", key: "Escape" }),
        ),
    );
    expect(isDragging()).toBe(false);
    wait(1000);
    mouse(header(), "mouseup", 20);
    mouse(header(), "click", 20);
    expect(isOpen()).toBe(true);
  });

  it("does not drag by the form, by the eye, or with another button", () => {
    mouse(find("#field"), "mousedown");
    mouse(find("#field"), "mousemove", 20);
    expect(isDragging()).toBe(false);
    mouse(find("#field"), "mouseup", 20);

    mouse(find("#eye"), "mousedown");
    mouse(find("#eye"), "mousemove", 20);
    expect(isDragging()).toBe(false);
    mouse(find("#eye"), "mouseup", 20);

    mouse(header(), "mousedown", 0, 1);
    mouse(header(), "mousemove", 20, 1);
    expect(isDragging()).toBe(false);
  });
});

describe("the grabbing cursor", () => {
  it("holds from the press to the drop, wherever the pointer is", () => {
    mouse(header(), "mousedown");
    expect(isGrabbing()).toBe(true);
    mouse(document.body, "mousemove", 400);
    expect(isDragging()).toBe(true);
    expect(isGrabbing()).toBe(true);
    mouse(document.body, "mouseup", 400);
    expect(isGrabbing()).toBe(false);
  });

  it("goes at the release of a plain click, which still toggles", () => {
    mouse(header(), "mousedown");
    mouse(header(), "mouseup");
    expect(isGrabbing()).toBe(false);
    mouse(header(), "click");
    expect(isOpen()).toBe(false);
  });

  it("goes at Escape, while the button is still down", () => {
    mouse(header(), "mousedown");
    mouse(header(), "mousemove", 20);
    act(
      () =>
        void document.dispatchEvent(
          new KeyboardEvent("keydown", { code: "Escape", key: "Escape" }),
        ),
    );
    expect(isGrabbing()).toBe(false);
    mouse(header(), "mousemove", 30);
    expect(isGrabbing()).toBe(false);
    mouse(header(), "mouseup", 30);
  });

  it("goes when the release was outside the window", () => {
    mouse(header(), "mousedown");
    act(
      () =>
        void document.body.dispatchEvent(
          new MouseEvent("mousemove", { bubbles: true, buttons: 0 }),
        ),
    );
    expect(isGrabbing()).toBe(false);
    mouse(header(), "mouseup");
  });

  it("does not show for a press on the form or the eye", () => {
    mouse(find("#field"), "mousedown");
    mouse(find("#eye"), "mousedown");
    expect(isGrabbing()).toBe(false);
  });
});

describe("a section row under a finger", () => {
  it("drags after a hold, and the release makes no click", () => {
    touch(header(), "touchstart", 0);
    wait(200);
    expect(isDragging()).toBe(false);
    wait(100);
    expect(isDragging()).toBe(true);
    expect(touch(header(), "touchmove", 30)).toBe(true);
    expect(touch(header(), "touchend", 30)).toBe(true);
    expect(isDragging()).toBe(false);
  });

  it("leaves a swipe to the panel", () => {
    touch(header(), "touchstart", 0);
    expect(touch(header(), "touchmove", 20)).toBe(false);
    wait(1000);
    expect(isDragging()).toBe(false);
    expect(touch(header(), "touchend", 20)).toBe(false);
  });

  it("leaves a tap to the browser", () => {
    touch(header(), "touchstart", 0);
    expect(touch(header(), "touchend", 0)).toBe(false);
    wait(1000);
    expect(isDragging()).toBe(false);
  });

  it("does not drag by the form", () => {
    touch(find("#field"), "touchstart", 0);
    wait(1000);
    expect(isDragging()).toBe(false);
  });
});

describe("a section row with the keyboard", () => {
  function press(on: HTMLElement, code: string) {
    act(
      () =>
        void on.dispatchEvent(
          new KeyboardEvent("keydown", {
            code,
            key: code,
            bubbles: true,
            cancelable: true,
          }),
        ),
    );
    wait(10);
  }

  it("picks up and drops with the grip, which is not in the header", () => {
    expect(header().contains(grip())).toBe(false);
    expect(grip().getAttribute("aria-label")).toBe("Reorder section");
    press(grip(), "Space");
    expect(isDragging()).toBe(true);
    press(grip(), "Space");
    expect(isDragging()).toBe(false);
    expect(isOpen()).toBe(true);
  });

  it("does not pick up with a key on the header", () => {
    press(header(), "Space");
    press(header(), "Enter");
    expect(isDragging()).toBe(false);
  });
});
