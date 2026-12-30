// @vitest-environment happy-dom
import en from "@lanjut/i18n/messages/en.json";
import { createEmptyResume, emptyRichTextValue } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import {
  type ResolvedLetter,
  resolveLetter,
} from "@lanjut/resume/letter/resolve-letter";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { IntlProvider } from "use-intl";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  type PageTextPage,
  PageTextPageContext,
} from "@/components/editor/page-text/page-text-context";
import { PageTextFrame } from "@/components/editor/page-text/page-text-frame";
import { allLetterBlocks } from "@/components/letter/letter-blocks";
import { LetterDocument } from "@/components/letter/letter-document";
import { withHeldPlaces } from "@/components/letter/letter-held";
import { LetterParts } from "@/components/letter/letter-parts";
import { letterToPreview } from "@/components/letter/letter-to-preview";

vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);

const paragraph = (text: string) => ({
  type: "paragraph",
  content: [{ type: "text", text }],
});

const RESUME = createEmptyResume("Resume");
const EMPTY = resolveLetter(
  {
    ...createLetter({ resumeId: RESUME.id, date: "2026-12-30" }),
    body: emptyRichTextValue(),
  },
  RESUME,
);
const withBody = (...texts: ReadonlyArray<string>): ResolvedLetter => ({
  ...EMPTY,
  body: { type: "doc", content: texts.map(paragraph) },
});

const container = document.createElement("div");
let root = createRoot(container);

beforeEach(() => {
  document.body.append(container);
  root = createRoot(container);
});

afterEach(() => {
  act(() => root.unmount());
  vi.restoreAllMocks();
});

describe("the editor in the body of a letter", () => {
  const dom = document.createElement("div");
  const placed = vi.fn();
  const view = { dom, placed } as never;

  function draw(letter: ResolvedLetter) {
    const page: PageTextPage = {
      document: letter,
      open: { id: "body/body", view },
      fieldId: null,
      restingId: null,
      quietId: null,
      opensOnFocus: { current: null },
      tabbedId: { current: null },
      step: () => false,
      start: () => undefined,
      openField: () => undefined,
      endRest: () => undefined,
    };
    act(() =>
      root.render(
        <IntlProvider locale="en" messages={en} timeZone="UTC">
          <PageTextPageContext value={page}>
            <LetterParts
              blocks={allLetterBlocks(withHeldPlaces(letterToPreview(letter)))}
              template="awal"
              hints="Why this job"
              Frame={PageTextFrame}
            />
          </PageTextPageContext>
        </IntlProvider>,
      ),
    );
  }

  it("never leaves its place when the first character comes or goes", () => {
    draw(EMPTY);
    const host = dom.parentElement;
    expect(host?.isConnected).toBe(true);
    expect(placed).toHaveBeenCalledTimes(1);
    for (const letter of [withBody("n"), withBody(" "), EMPTY]) {
      draw(letter);
      expect(dom.parentElement).toBe(host);
      expect(host?.isConnected).toBe(true);
    }
    // A second call means that the element was taken out and put back.
    expect(placed).toHaveBeenCalledTimes(1);
  });
});

describe("the page count of a letter", () => {
  // A layout of equal units, one under the other: 240px for each paragraph
  // or part. An A4 page holds 1026px or less, so four units fit on it.
  const UNIT_PX = 240;

  function stubLayout() {
    vi.stubGlobal(
      "ResizeObserver",
      class {
        observe() {}
        disconnect() {}
      },
    );
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(
      function (this: Element) {
        const layer = this.closest("[aria-hidden]");
        const units = Array.from(
          layer?.querySelectorAll("[data-letter-block]") ?? [],
        ).flatMap((block) => {
          const parts = Array.from(block.querySelectorAll(".letter-body > p"));
          return parts.length === 0 ? [block] : parts;
        });
        const top = Math.max(0, units.indexOf(this)) * UNIT_PX;
        return { top, height: UNIT_PX } as DOMRect;
      },
    );
  }

  /** The count that the page reports. */
  function count(letter: ResolvedLetter) {
    const onPages = vi.fn();
    const preview = letterToPreview(letter);
    act(() =>
      root.render(
        <IntlProvider locale="en" messages={en} timeZone="UTC">
          <LetterDocument
            letter={preview}
            printed={preview}
            template="awal"
            hints="Why this job"
            onPages={onPages}
          />
        </IntlProvider>,
      ),
    );
    return onPages.mock.lastCall?.[0];
  }

  // It prints the header, the date, the greeting, and the closing: 4 units.
  // The screen adds the recipient and the subject.
  const paragraphs = (length: number) =>
    withBody(...Array.from({ length }, (_, index) => `Paragraph ${index}`));

  it.each([
    [0, 1],
    [4, 2],
    [8, 3],
    [9, 4],
  ])("leaves the placeholders out with %i paragraphs", (length, pages) => {
    stubLayout();
    expect(count(paragraphs(length))).toBe(pages);
  });
});
