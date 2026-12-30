import {
  createEmptyResume,
  emptyRichTextValue,
  type Resume,
  type ResumeLanguage,
  SAMPLE_RESUMES,
} from "@lanjut/resume";
import { createLetter } from "@lanjut/resume/letter/create-letter";
import { LETTER_LABELS } from "@lanjut/resume/letter/letter-labels";
import {
  type ResolvedLetter,
  resolveLetter,
} from "@lanjut/resume/letter/resolve-letter";
import { richBlocksToText } from "@lanjut/resume/rich-content";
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

function letterOf(params: LetterParams): ResolvedLetter {
  const { resume, body } = params;
  const letter = resolveLetter(
    createLetter({
      resumeId: resume.id,
      date: "2026-12-30",
      application: { company: "Northwind", role: "Platform engineer" },
    }),
    resume,
  );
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

/** About 300 words, the length of a typical letter. */
const TYPICAL_BODY = doc([
  paragraph(
    "Your posting asks for someone who can keep a payment platform calm while it grows. That is the work I like most, and it is the work I have done for the last six years. I have followed your engineering notes since you moved to regional clusters, and the problems you describe there are the ones I solve every week.",
  ),
  paragraph(
    "In my current role I lead the platform team of an online store with two million orders a month. When I joined, a release took most of a day and failed about once in every five attempts. I moved the services to one pipeline, wrote the rollback plan with the people on call, and trained each team to release its own work. A release now takes twenty minutes. The number of failed releases fell to one in sixty, and nobody has worked a weekend for a release since last spring.",
  ),
  paragraph(
    "Before that I spent three years on the billing system of a telecom company. I replaced a nightly batch with a queue, so customers saw their balance within a minute and not on the next morning. The change also cut the calls to the support desk by a third. I learned there to measure a problem first, to change one thing at a time, and to write down what we found, so the next person does not start from zero.",
  ),
  paragraph(
    "I would bring the same habits to your team: short plans, small changes, and clear notes. I also like to teach. I run a study group for new engineers every second week, and two of its members now lead services of their own.",
  ),
  paragraph(
    "I can start in March, and I am free for a call on any weekday afternoon. My phone number and email address are at the top of this page. Thank you for the time that you take to read this letter.",
  ),
]);

const TYPICAL_MARKS = [
  "Your posting asks",
  "In my current role",
  "Before that I spent",
  "I would bring the same",
  "I can start in March",
  "to read this letter",
];

const FILLER =
  "This sentence fills the paragraph so that it wraps over several lines of the page. ";

const LONG_COUNT = 11;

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
  letter: ResolvedLetter,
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
  letter: ResolvedLetter;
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

  const typical = letterOf({ resume, body: TYPICAL_BODY });
  const typicalPages = await extractPdfPages(
    await render({ takumi, letter: typical, template }),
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
        A.join(typicalPages, "\n"),
        letterMarks(typical, TYPICAL_MARKS),
        `${label} typical`,
      ),
    ),
    A.concat(
      failWhen(
        A.length(typicalPages) !== 1,
        `${label}: a letter of 300 words needs one page`,
      ),
    ),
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

/** A new letter as it starts, with the template text and nothing typed. */
async function checkTemplateText(
  takumi: TakumiRenderer,
  language: ResumeLanguage,
): Promise<ReadonlyArray<string>> {
  const { body, ...started } = createLetter({
    resumeId: "template",
    date: "2026-12-30",
    application: { company: "Northwind", role: "Platform engineer" },
  });
  const recipient = {
    name: "Alex Morgan",
    role: "Head of Engineering",
    company: "Northwind",
    address: "Harbour Street 12",
  };
  const letter = resolveLetter(
    { ...started, recipient },
    SAMPLE_RESUMES[language],
  );
  const preview = letterToPreview(letter);
  const marks = letterMarks(letter, richBlocksToText(preview.body));
  const label = `LETTER TEMPLATE TEXT (${language})`;
  const [docx, ...pdfs] = await Promise.all([
    Packer.toBuffer(buildLetterDocx(preview)).then(extractDocxText),
    ...A.map(TEMPLATES, (summary) =>
      render({ takumi, letter, template: summary.id }).then(extractPdfPages),
    ),
  ]);
  return A.flat([
    failWhen(body !== undefined, `${label}: a new letter stores its text`),
    orderErrors(docx, marks, `${label} DOCX`),
    orderErrors(letterToText(preview), marks, `${label} TXT`),
    ...A.map(A.zip(TEMPLATES, pdfs), ([summary, pages]) => {
      const name = `${label} PDF ${summary.id}`;
      return A.concat(
        orderErrors(A.join(pages, "\n"), marks, name),
        failWhen(A.length(pages) !== 1, `${name}: needs one page`),
      );
    }),
  ]);
}

/** A letter with an emptied body: no hint and no held line goes into a file. */
async function checkEmpty(
  takumi: TakumiRenderer,
): Promise<ReadonlyArray<string>> {
  const resume = createEmptyResume("Resume");
  const letter = resolveLetter(
    {
      ...createLetter({ resumeId: resume.id, date: "2026-12-30" }),
      body: emptyRichTextValue(),
    },
    resume,
  );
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
 * language in all three formats, the template text in every language and
 * template, and a letter with an emptied body.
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
      ...A.map(languages, (language) => checkTemplateText(takumi, language)),
      checkEmpty(takumi),
    ]);
    console.log("LETTER: templates, languages, and an empty letter checked");
    return A.flat(errors);
  } finally {
    await takumi.close();
  }
}
