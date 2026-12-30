import { A, D, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { tiptapToRichBlocks } from "../rich-content";
import type { Resume } from "../types";
import type { CoverLetter } from "./letter";
import { resumeFacts } from "./letter-facts";
import { LETTER_TEMPLATES, type TemplateWords } from "./letter-template";

/** Every placeholder in every language: a text can outlive a change of language. */
const PLACEHOLDERS: ReadonlyArray<string> = pipe(
  Object.values(LETTER_TEMPLATES),
  A.flatMap((template) => Object.values(template.placeholders)),
  A.uniq,
);

const PLACEHOLDER = new RegExp(
  pipe(
    PLACEHOLDERS,
    A.map((text) => text.replace(/[[\]]/g, "\\$&")),
    A.join("|"),
  ),
  "g",
);

export interface PlaceholderSpan {
  from: number;
  to: number;
}

/**
 * Where a text still holds a placeholder of Lanjut. Brackets that the person
 * types around other words are theirs.
 */
export function placeholderSpans(text: string): ReadonlyArray<PlaceholderSpan> {
  return A.map([...text.matchAll(PLACEHOLDER)], (match) => ({
    from: match.index,
    to: match.index + match[0].length,
  }));
}

/** How many placeholders the person still has to fill in or delete. */
export function countPlaceholders(body: JSONContent): number {
  return pipe(
    tiptapToRichBlocks(body),
    A.flatMap((block) =>
      block.type === "paragraph" ? [block.runs] : block.items,
    ),
    A.map((runs) =>
      A.join(
        A.map(runs, (run) => run.text),
        "",
      ),
    ),
    A.reduce(0, (count, line) => count + A.length(placeholderSpans(line))),
  );
}

/** A name such as "Acme Inc." brings the period of its sentence along. */
function paragraph(text: string): JSONContent {
  const content = [{ type: "text", text: text.replace(/\.\.(?=\s|$)/g, ".") }];
  return { type: "paragraph", content };
}

/**
 * The text of a letter that the person has not edited: the template in the
 * language of the résumé, with the facts that are known.
 */
export function templateBody(letter: CoverLetter, resume: Resume): JSONContent {
  const template = LETTER_TEMPLATES[resume.language];
  const { headline, jobTitle, employer } = resumeFacts(resume);
  const known = {
    role: S.trim(letter.subjectRole ?? ""),
    company: S.trim(letter.recipient.company),
    jobTitle,
    employer,
  };
  const words: TemplateWords = {
    ...template.placeholders,
    ...D.reject(known, S.isEmpty),
  };
  const isHeadlineOnly = S.isEmpty(jobTitle) && S.isNotEmpty(headline);
  const background = isHeadlineOnly
    ? template.headline(headline)
    : template.job(words);
  const space = resume.language === "zh" ? "" : " ";
  return {
    type: "doc",
    content: [
      paragraph(template.opening(words)),
      paragraph(`${background}${space}${template.proof(words)}`),
      paragraph(template.close),
    ],
  };
}
