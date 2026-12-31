/**
 * Writes what the web's feedback code makes of the same texts and reports, for
 * `tests/feedback.rs`. Run it again when that code or its words change:
 * `bun apps/desktop/scripts/generate-feedback-fixtures.ts`.
 *
 * `FEEDBACK_WEB` names another `apps/web`, for a branch that is not merged.
 * `FEEDBACK_RANDOM` sets how many random texts it writes.
 */
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { createRandom, writeLines } from "./parity-files";

const WEB = process.env.FEEDBACK_WEB ?? join(import.meta.dirname, "../../web");
const RANDOM = Number(process.env.FEEDBACK_RANDOM ?? 300);
const load = (path: string) => import(pathToFileURL(join(WEB, path)).href);

const { safeInline, safeTitle } = await load(
  "src/lib/feedback/feedback-safe-inline.ts",
);
const { linesToMarkdown, linesToText, readAnswer, readPlainText } = await load(
  "src/lib/feedback/feedback-safe-text.ts",
);
const { buildFeedbackIssue } = await load("src/lib/feedback/feedback-issue.ts");
const { pageName, resumeDetails } = await load(
  "src/lib/feedback/feedback-details.ts",
);
const { areaForPathname, buildFallbackIssueUrl } = await load(
  "src/lib/github-issue.ts",
);
const { isRichEmpty, richToMarkdown } = await load(
  "src/lib/feedback/feedback-markdown.ts",
);
const { parseSimilarIssues, similarIssuesQuery } = await load(
  "src/lib/feedback/similar-issues.ts",
);
const { createFeedbackReportSchema } = await load(
  "src/lib/feedback/feedback-schema.ts",
);

const TEXTS = [
  "",
  "   ",
  "Hi @octocat, and @github/support.",
  "\\@octocat @**octocat** **@**octocat @<ins>octocat</ins>",
  "请@octocat看#12和GH-3　漢　字　",
  "＠octocat ＃12 &#64;octocat &commat;x",
  "\u200b@octocat G\u200bH-1 G\u200dH-1 w\u00adww.x.test",
  "#1 GH-1 octo/repo#1 (#4). deadbeefcafe octo/repo@deadbee 1234567",
  "x\u200ddeadbee deadbeeé deadbee\u2139 dead\\beef 1234567ſ \u212a1234567",
  "http://x.test www.x.test ftp://x.test a@x.test mailto:a@x.test x.dev/y",
  "[safe](<https://x.test>) [https://x.test](<https://x.test>) [](<a b>)",
  "[a\\]b **c** _d_](< https://x.test >) [[a](<https://a.test>)](<b>)",
  "**bold** _italic_ <ins>under</ins> **_<ins>all</ins>_** ** _ </ins>x",
  "1. one\n2. two\n   - deep\n      - deeper\n\n   text\nafter\n- x\n-\n- ",
  "- a\n  b\n    c\n                    - far\n1) no\n12345678901. no",
  "1. \n2) x\n+ y\n= z\n: q\n---\n> quote\n# head\n| a | b |",
  "`a` `` ` `` :smile: $x$ `@a` `@b` @`c` @a @b",
  "a\r\nb\rc\u0085d\u2028e\tf\u000bg\u0000h",
  "\ud83d\udc68\u200d\ud83d\udc69 می\u200cخواهم नमस्\u200dते",
  "<script>alert(1)</script> <!-- x --> <b>b</b> ~~s~~ {#a}",
  `${"word ".repeat(30)}@end`,
  `${"漢".repeat(80)}`,
  `${"a".repeat(59)}\ud83d\udc68 b c`,
];

const PIECES = [
  ..."@#$*_`[]<>()\\/:.,-+=|~&!?'\" \n\n  1290afgxz",
  ..."漢字かカ　、。（）：“”é\u200d\u200c\u200b\u00a0\u2028\u0085\r\t",
  ...["**", "<ins>", "</ins>", "](<", ">)", "GH-1", "www.", "https://x.y/z"],
  ...["1. ", "- ", "\n- ", "\n   - ", "\n1. ", "\n      2. ", "deadbeef"],
  ...["＠", "＃", "ﬀ", "ſ", "\u212a", "\ud83d\ude00", ":a:", "cve-1", "word "],
];
const random = createRandom(20261230);
const randomText = (longest: number) =>
  Array.from(
    { length: 1 + random(longest) },
    () => PIECES[random(PIECES.length)],
  ).join("");
const texts = [
  ...TEXTS,
  ...Array.from({ length: RANDOM }, () => randomText(40)),
];

writeLines(
  "feedback-texts",
  texts.map((text) => ({
    text,
    marked: linesToMarkdown(readAnswer(text)),
    markedText: linesToText(readAnswer(text)),
    plain: linesToMarkdown(readPlainText(text)),
    plainText: linesToText(readPlainText(text)),
    inline: safeInline(text),
    title: safeTitle(text),
  })),
);

const pick = <T>(values: ReadonlyArray<T>) => values[random(values.length)];
const AREAS = [
  "editor",
  "preview",
  "pdf",
  "word",
  "other-export",
  "import",
  "templates",
  "library",
  "home",
  "other",
];
const schema = createFeedbackReportSchema(
  (key: string, values?: { max: number }) =>
    values ? `${key} ${values.max}` : key,
);
const LONG = [
  ["title", 90],
  ["name", 80],
  ["current", 500],
  ["suggested", 500],
  ["steps", 4000],
  ["note", 4000],
  ["workaround", 4000],
] as const;
const FIELDS = [
  "title",
  "steps",
  "expected",
  "actual",
  "goal",
  "idea",
  "workaround",
  "current",
  "suggested",
  "note",
  "name",
];

/** The fields of every kind, as the form holds them. */
function form(index: number) {
  const values: Record<string, string> = {
    kind: ["bug", "idea", "wording"][index % 3] ?? "bug",
    area: pick(AREAS) ?? "other",
    frequency: pick(["always", "sometimes", "once"]) ?? "once",
    impact: pick(["nice", "time", "blocker"]) ?? "nice",
    language: pick(["en", "id", "fr", "es", "de", "pt", "zh"]) ?? "en",
  };
  for (const field of FIELDS) {
    values[field] =
      random(8) === 0 ? (pick(["", " \n"]) ?? "") : randomText(20);
  }
  const [field, max] = LONG[index % LONG.length] ?? LONG[0];
  // On the limit, and one over it, with a letter of two UTF-16 units.
  if (index % 5 === 0) values[field] = ` ${"x".repeat(max - 1)}\ud83d\ude00 `;
  if (index % 5 === 1) values[field] = `${"x".repeat(max)}\ud83d\ude00`;
  return values;
}

const details = {
  app: "2.0.0",
  platform: "Desktop",
  browser: " ",
  os: "Windows | 11 @x",
  language: "English",
  page: "Editor",
};
writeLines(
  "feedback-reports",
  Array.from({ length: 150 }, (_, index) => form(index)).map((values) => {
    const checked = schema.safeParse(values);
    if (!checked.success) {
      const problems = checked.error.issues.map(
        (issue: { path: string[]; message: string }) => [
          issue.path[0],
          issue.message,
        ],
      );
      return { form: values, problems };
    }
    const relay = buildFeedbackIssue(checked.data, details);
    const github = buildFeedbackIssue(checked.data, undefined, "github");
    return {
      form: values,
      report: checked.data,
      relay,
      github,
      url: buildFallbackIssueUrl(relay),
    };
  }),
);

const PATHS = [
  ["/", false],
  ["/workspace", false],
  ["/workspace/x", true],
  ["/workspace/x/letter/y", false],
  ["/template", false],
  ["/profile", false],
  ["/tracker", false],
  ["/changelog", false],
  ["/guide", false],
] as const;
const resume = (
  templateId: string,
  font: string | undefined,
  language: string,
) => resumeDetails({ templateId, font, language });
writeLines("feedback-details", [
  {
    pages: PATHS.map(([path, editing]) => [
      pageName(path, editing),
      areaForPathname(path, editing),
    ]),
    looks: [
      ["ketat", undefined, "en"],
      ["luasa", "open-sans", "zh"],
      ["ketat", "gone", "pt"],
    ].map(([templateId = "", font, language = ""]) => ({
      templateId,
      font,
      language,
      details: resume(templateId, font, language),
    })),
  },
]);

type Node = Record<string, unknown>;
const WORDS = [
  ..."ab \u6f22 \\*_[]<>#|~`",
  ..."- |+ |1. |2) |10. |word|<ins>|**|\ud83d\ude00|&|@x".split("|"),
];
const MARKS = [
  { type: "bold" },
  { type: "italic" },
  { type: "underline" },
  { type: "link", attrs: { href: "https://x.test/a_b" } },
];
const some = <T>(count: number, make: (index: number) => T) =>
  Array.from({ length: count }, (_, index) => make(index));

function paragraph(): Node {
  const content: Node[] = [];
  for (const _ of some(random(4), () => 0)) {
    const marks = MARKS.filter(() => random(4) === 0);
    const text = some(1 + random(5), () => pick(WORDS)).join("");
    const last = content.at(-1);
    // The editor never has two texts with the same marks side by side.
    if (last && JSON.stringify(last.marks ?? []) === JSON.stringify(marks)) {
      last.text = `${last.text}${text}`;
    } else {
      content.push({ type: "text", text, ...(marks.length > 0 && { marks }) });
    }
  }
  return { type: "paragraph", ...(content.length > 0 && { content }) };
}

function list(depth: number): Node {
  const type = pick(["bulletList", "orderedList"]);
  const start = type === "orderedList" && random(3) === 0 ? 2 + random(9) : 1;
  const content = some(1 + random(3), () => ({
    type: "listItem",
    content: [
      paragraph(),
      ...some(random(3), () =>
        depth < 3 && random(2) === 0 ? list(depth + 1) : paragraph(),
      ),
    ],
  }));
  return { type, ...(start > 1 && { attrs: { start } }), content };
}

// Answers of the rich text field, as the form writes them for the report.
writeLines(
  "feedback-rich",
  some(RANDOM, () => {
    const blocks = some(1 + random(4), () =>
      random(2) === 0 ? list(1) : paragraph(),
    );
    const doc = { type: "doc", content: blocks };
    return { doc, marked: isRichEmpty(doc) ? "" : richToMarkdown(doc) };
  }),
);

const ISSUE = { number: 7, title: "PDF", state: "open", url: "https://x.test" };
writeLines("feedback-similar", [
  {
    queries: [
      ...texts,
      "a".repeat(99) + "\ud83d\ude00",
      "\u{20000}".repeat(60),
    ].map((text) => [text, similarIssuesQuery(text)]),
    answers: [
      { issues: [ISSUE, { ...ISSUE, state: "closed" }] },
      { issues: [{ ...ISSUE, number: "7" }, { ...ISSUE, title: null }, ISSUE] },
      { issues: [{ ...ISSUE, state: "merged" }, { ...ISSUE, url: 1 }, null] },
      { issues: {} },
      [ISSUE],
      null,
    ].map((answer) => [answer, parseSimilarIssues(answer).length]),
  },
]);
