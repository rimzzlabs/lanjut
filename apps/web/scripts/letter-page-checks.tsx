import en from "@lanjut/i18n/messages/en.json";
import { createEmptyResume, emptyRichTextValue } from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import { RECIPIENT_FIELDS } from "@lanjut/resume/letter/letter";
import { LETTER_LABELS } from "@lanjut/resume/letter/letter-labels";
import {
  type ResolvedLetter,
  resolveLetter,
} from "@lanjut/resume/letter/resolve-letter";
import { TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { A, pipe, S } from "@mobily/ts-belt";
import { renderToStaticMarkup } from "react-dom/server";
import { IntlProvider } from "use-intl";
import {
  type PageTextPage,
  PageTextPageContext,
} from "@/components/editor/page-text/page-text-context";
import { PageTextFrame } from "@/components/editor/page-text/page-text-frame";
import { allLetterBlocks } from "@/components/letter/letter-blocks";
import { withHeldPlaces } from "@/components/letter/letter-held";
import { LetterParts } from "@/components/letter/letter-parts";
import { letterToPreview } from "@/components/letter/letter-to-preview";

const HINTS = A.join(LETTER_LABELS.en.hints, "\n\n");

function pageOf(document: ResolvedLetter): PageTextPage {
  return {
    document,
    open: null,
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
}

/** The parts of a letter as the editor draws them, with no text in use. */
function drawEditable(letter: ResolvedLetter, template: TemplateId): string {
  return renderToStaticMarkup(
    <IntlProvider locale="en" messages={en} timeZone="UTC">
      <PageTextPageContext value={pageOf(letter)}>
        <LetterParts
          blocks={allLetterBlocks(withHeldPlaces(letterToPreview(letter)))}
          template={template}
          hints={HINTS}
          Frame={PageTextFrame}
        />
      </PageTextPageContext>
    </IntlProvider>,
  );
}

function textIds(html: string): ReadonlyArray<string> {
  return A.map(
    Array.from(html.matchAll(/data-page-text="([^"]*)"/g)),
    (match) => match[1] ?? "",
  );
}

const RESUME = createEmptyResume("Resume");

const EMPTY_LETTER: ResolvedLetter = {
  ...resolveLetter(
    createLetter({ resumeId: RESUME.id, date: "2026-12-30" }),
    RESUME,
  ),
  date: "",
  recipient: { name: "", role: "", company: "", address: "" },
  subject: "",
  greeting: "",
  closing: "",
  signature: "",
  body: emptyRichTextValue(),
};

/** The texts that a person can leave as one space print nothing. */
const SPACED_LETTER: ResolvedLetter = {
  ...EMPTY_LETTER,
  recipient: { name: " ", role: " ", company: " ", address: " " },
  subject: " ",
  greeting: " ",
  body: {
    type: "doc",
    content: [{ type: "paragraph", content: [{ type: "text", text: " " }] }],
  },
  closing: " ",
  signature: " ",
};

const NAMED_LETTER: ResolvedLetter = {
  ...EMPTY_LETTER,
  recipient: { ...EMPTY_LETTER.recipient, company: "Northwind" },
};

/** The header belongs to the résumé, so nothing in it is a text of the letter. */
const EVERY_TEXT = [
  "date/letterDate",
  ...A.map(RECIPIENT_FIELDS, (field) => `recipient/recipient/${field}`),
  "subject/subject",
  "greeting/greeting",
  "body/body",
  "signOff/closing",
  "signOff/signature",
];

function checkTemplate(template: TemplateId): ReadonlyArray<string> {
  const errors = pipe(
    [
      ["empty", EMPTY_LETTER],
      ["spaced", SPACED_LETTER],
      ["named", NAMED_LETTER],
    ] as const,
    A.map(([name, letter]) => {
      const html = drawEditable(letter, template);
      if (name === "spaced" && html !== drawEditable(EMPTY_LETTER, template)) {
        return [`LETTER PAGE ${template}: a text of one space has no way back`];
      }
      const ids = textIds(html);
      const places = A.map(EVERY_TEXT, (id) => {
        const count = A.length(A.filter(ids, (found) => found === id));
        if (count === 1) return "";
        return `LETTER PAGE ${template}: the ${name} letter has ${count} places for ${id}`;
      });
      const inHeader = pipe(
        ids,
        A.filter((id) => S.startsWith(id, "header/")),
        A.map((id) => `LETTER PAGE ${template}: ${id} can be edited`),
      );
      return A.concat(places, inHeader);
    }),
    A.flat,
  );
  return A.filter(errors, S.isNotEmpty);
}

/**
 * Every text of a letter has exactly one place to click on the page, also in a
 * letter with nothing in it.
 */
export function runLetterPageChecks(): ReadonlyArray<string> {
  const errors = A.flatMap(TEMPLATES, (summary) => checkTemplate(summary.id));
  console.log("LETTER PAGE: every text of an empty letter has one place");
  return errors;
}
