import {
  type Resume,
  type ResumeLanguage,
  SAMPLE_RESUMES,
} from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import type { CoverLetter } from "@lanjut/resume/letter/letter";
import { LETTER_LABELS } from "@lanjut/resume/letter/letter-labels";
import { createProfile } from "@lanjut/resume/profile";
import { TEMPLATES, type TemplateId } from "@lanjut/resume/templates";
import { A, pipe, S } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { Packer } from "docx";
import { buildLetterDocx } from "@/components/letter/letter-to-docx";
import { letterToPreview } from "@/components/letter/letter-to-preview";
import { letterToText } from "@/components/letter/letter-to-text";
import {
  extractDocxText,
  extractPdfPages,
  extractPdfText,
} from "./extract-text";
import {
  loadTakumiRenderer,
  type TakumiRenderer,
} from "./load-takumi-renderer";

const LETTER_SPACINGS: ReadonlyArray<number> = [-0.5, 0, 0.5];

function paragraph(text: string): JSONContent {
  return { type: "paragraph", content: [{ type: "text", text }] };
}

function bulletList(items: ReadonlyArray<string>): JSONContent {
  return {
    type: "bulletList",
    content: [
      ...A.map(items, (item) => ({
        type: "listItem",
        content: [paragraph(item)],
      })),
    ],
  };
}

function doc(content: ReadonlyArray<JSONContent>): JSONContent {
  return { type: "doc", content: [...content] };
}

interface LetterParams {
  resume: Resume;
  body: JSONContent;
}

function letterOf(params: LetterParams): CoverLetter {
  const { resume, body } = params;
  const letter = createLetter({
    title: "Platform engineer, Northwind",
    date: "2026-12-30",
    profile: createProfile("Profile"),
    language: resume.language,
    resume,
    application: { company: "Northwind", role: "Platform engineer" },
  });
  return {
    ...letter,
    recipient: {
      ...letter.recipient,
      name: "Alex Morgan",
      role: "Head of Engineering",
      address: "Harbour Street 12",
    },
    signature: `${letter.signature} (signed)`,
    body,
  };
}

const SHORT_BODY = doc([
  paragraph("FIRST opens the letter with an official, specific reason."),
  bulletList(["SECOND is a list item.", "THIRD is another list item."]),
  paragraph("FOURTH says what comes next."),
]);

const SHORT_MARKS = ["FIRST", "SECOND", "THIRD", "FOURTH"];

const CHINESE_BODY = doc([
  paragraph("甲：我对这个职位感兴趣。"),
  paragraph("乙：我负责过支付平台的迁移。"),
]);

const FILLER =
  "This sentence fills the paragraph so that it wraps over several lines of the page. ";

const LONG_COUNT = 14;

/** Paragraphs that name their own start and end, to see where a page breaks. */
const LONG_BODY = doc(
  A.makeWithIndex(LONG_COUNT, (index) =>
    paragraph(`START-${index} ${S.repeat(FILLER, 5)}END-${index}`),
  ),
);

const WORD_COUNT = 1400;

/** One paragraph that no page can hold. */
const GIANT_BODY = doc([
  paragraph(
    A.join(
      A.makeWithIndex(WORD_COUNT, (index) => `w${index}`),
      " ",
    ),
  ),
]);

/** Fails unless every mark is there, each one after the mark before it. */
function orderErrors(
  text: string,
  marks: ReadonlyArray<string>,
  label: string,
): ReadonlyArray<string> {
  // A template can set a name in capitals, and a script font parts no words.
  const flat = (value: string) =>
    S.toLowerCase(S.replaceByRe(value, /\s+/g, ""));
  const haystack = flat(text);
  return A.reduce(
    marks,
    { from: 0, errors: [] as ReadonlyArray<string> },
    (state, mark) => {
      const at = haystack.indexOf(flat(mark), state.from);
      if (at >= 0) return { ...state, from: at + S.length(flat(mark)) };
      const error = `${label}: "${mark}" is missing or out of order`;
      return { ...state, errors: A.append(state.errors, error) };
    },
  ).errors;
}

/** The parts of a letter in the one order that every export must keep. */
function letterMarks(
  letter: CoverLetter,
  body: ReadonlyArray<string>,
): ReadonlyArray<string> {
  const preview = letterToPreview(letter);
  return [
    preview.header.fullName,
    preview.header.headline,
    ...A.map(preview.header.contacts, (contact) => contact.value),
    preview.date,
    ...A.map(preview.recipient, (line) => line.text),
    preview.subject,
    preview.greeting,
    ...body,
    preview.closing,
    preview.signature,
  ];
}

interface RenderParams {
  takumi: TakumiRenderer;
  letter: CoverLetter;
  template: TemplateId;
}

function render(params: RenderParams): Promise<Uint8Array> {
  const { takumi, letter, template } = params;
  return takumi.renderLetter({
    preview: letterToPreview(letter),
    template,
    readFile: takumi.readFontFile,
  });
}

async function checkTemplate(
  takumi: TakumiRenderer,
  template: TemplateId,
): Promise<ReadonlyArray<string>> {
  const label = `LETTER(${template})`;
  const resume = SAMPLE_RESUMES.en;
  const short = letterOf({ resume, body: SHORT_BODY });
  const spaced = await Promise.all(
    A.map(LETTER_SPACINGS, async (letterSpacing) => {
      const letter = { ...short, letterSpacing };
      const pages = await extractPdfPages(
        await render({ takumi, letter, template }),
      );
      const name = `${label} spacing ${letterSpacing}`;
      return A.concat(
        orderErrors(
          A.join(pages, "\n"),
          letterMarks(letter, SHORT_MARKS),
          name,
        ),
        failWhen(
          A.length(pages) !== 1,
          `${name}: a short letter needs one page`,
        ),
      );
    }),
  );

  const long = letterOf({ resume, body: LONG_BODY });
  const longPages = await extractPdfPages(
    await render({ takumi, letter: long, template }),
  );
  const starts = A.flatMap(A.range(0, LONG_COUNT - 1), (index) => [
    `START-${index} `,
    `END-${index}`,
  ]);
  const pageOf = (mark: string) =>
    longPages.findIndex((page) =>
      new RegExp(`${mark}(?!\\d)`).test(S.replaceByRe(page, /\s+/g, " ")),
    );
  const split = A.filter(
    A.range(0, LONG_COUNT - 1),
    (index) => pageOf(`START-${index}`) !== pageOf(`END-${index}`),
  );

  const giant = letterOf({ resume, body: GIANT_BODY });
  const giantPages = await extractPdfPages(
    await render({ takumi, letter: giant, template }),
  );
  const words = A.makeWithIndex(WORD_COUNT, (index) => `w${index}`);

  console.log(
    `${label}: long letter ${longPages.length} pages, one long paragraph ${giantPages.length} pages`,
  );
  return pipe(
    A.flat(spaced),
    A.concat(
      orderErrors(
        A.join(longPages, "\n"),
        letterMarks(long, starts),
        `${label} long`,
      ),
    ),
    A.concat(
      failWhen(longPages.length !== 2, `${label}: long letter needs two pages`),
    ),
    A.concat(
      A.map(split, (index) => `${label}: paragraph ${index} split by a page`),
    ),
    A.concat(
      orderErrors(
        A.join(giantPages, "\n"),
        letterMarks(giant, words),
        `${label} giant`,
      ),
    ),
    A.concat(
      failWhen(giantPages.length < 2, `${label}: giant paragraph on one page`),
    ),
  );
}

function failWhen(failed: boolean, message: string): ReadonlyArray<string> {
  return failed ? [message] : [];
}

async function checkLanguage(
  takumi: TakumiRenderer,
  language: ResumeLanguage,
): Promise<ReadonlyArray<string>> {
  const isChinese = language === "zh";
  const letter = letterOf({
    resume: SAMPLE_RESUMES[language],
    body: isChinese ? CHINESE_BODY : SHORT_BODY,
  });
  const marks = letterMarks(
    letter,
    isChinese ? ["甲：我对", "乙：我负责过"] : SHORT_MARKS,
  );
  const preview = letterToPreview(letter);
  const [pdf, docx] = await Promise.all([
    render({ takumi, letter, template: "awal" }).then(extractPdfText),
    Packer.toBuffer(buildLetterDocx(preview)).then(extractDocxText),
  ]);
  return A.flat([
    orderErrors(pdf, marks, `LETTER PDF (${language})`),
    orderErrors(docx, marks, `LETTER DOCX (${language})`),
    orderErrors(letterToText(preview), marks, `LETTER TXT (${language})`),
  ]);
}

/** A new letter with no body: no hint and no held line goes into a file. */
async function checkEmpty(
  takumi: TakumiRenderer,
): Promise<ReadonlyArray<string>> {
  const letter = createLetter({
    title: "Untitled",
    date: "2026-12-30",
    profile: createProfile("Profile"),
    language: "en",
  });
  const preview = letterToPreview(letter);
  const files = {
    PDF: await render({ takumi, letter, template: "awal" }).then(
      extractPdfText,
    ),
    DOCX: await extractDocxText(
      await Packer.toBuffer(buildLetterDocx(preview)),
    ),
    TXT: letterToText(preview),
  };
  const never = A.concat(LETTER_LABELS.en.hints, ["\u200b", "undefined"]);
  return A.flatMap(Object.entries(files), ([name, text]) =>
    pipe(
      never,
      A.filter((words) => S.includes(text, words)),
      A.map((words) => `LETTER ${name}: an empty letter exports "${words}"`),
    ),
  );
}

/**
 * The export checks of a cover letter: each template at three letter
 * spacings, a letter of two pages, a paragraph longer than a page, every
 * language in all three formats, and a letter with nothing written yet.
 */
export async function runLetterChecks(): Promise<ReadonlyArray<string>> {
  const takumi = await loadTakumiRenderer();
  const languages = Object.keys(
    SAMPLE_RESUMES,
  ) as ReadonlyArray<ResumeLanguage>;
  try {
    const errors = await Promise.all([
      ...A.map(TEMPLATES, (summary) => checkTemplate(takumi, summary.id)),
      ...A.map(languages, (language) => checkLanguage(takumi, language)),
      checkEmpty(takumi),
    ]);
    console.log("LETTER: templates, languages, and an empty letter checked");
    return A.flat(errors);
  } finally {
    await takumi.close();
  }
}
