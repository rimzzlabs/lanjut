import type { JSONContent } from "@tiptap/core";
import { micromark } from "micromark";
import { gfm, gfmHtml } from "micromark-extension-gfm";
import { describe, expect, it } from "vitest";
import {
  buildFeedbackIssue,
  buildFeedbackOutline,
} from "../src/lib/feedback/feedback-issue";
import { richToMarkdown } from "../src/lib/feedback/feedback-markdown";
import {
  safeInline,
  safeTitle,
} from "../src/lib/feedback/feedback-safe-inline";
import {
  linesToMarkdown,
  linesToText,
  readAnswer,
  readPlainText,
  type SafeLine,
} from "../src/lib/feedback/feedback-safe-text";
import {
  type FeedbackDetails,
  type FeedbackReport,
  feedbackReportSchema,
} from "../src/lib/feedback/feedback-schema";

/** GitHub-flavored Markdown to HTML, with raw HTML kept so a test can see it. */
function render(markdown: string): string {
  return micromark(markdown, {
    allowDangerousHtml: true,
    extensions: [gfm()],
    htmlExtensions: [gfmHtml()],
  });
}

function safe(answer: string): string {
  return render(linesToMarkdown(readAnswer(answer)));
}

/** What the parser took as code, piece by piece. */
function codeOf(html: string): string[] {
  return [...html.matchAll(/<code>([\s\S]*?)<\/code>/g)].map((match) =>
    decode(match[1] ?? ""),
  );
}

/** What the writer meant as code, piece by piece. */
function codeMeant(lines: ReadonlyArray<SafeLine>): string[] {
  return lines.flatMap((line) =>
    line.segments.flatMap((segment) =>
      segment.chunks.filter((chunk) => chunk.code).map((chunk) => chunk.text),
    ),
  );
}

const ENTITIES: Record<string, string> = {
  "&amp;": "&",
  "&lt;": "<",
  "&gt;": ">",
  "&quot;": '"',
};

function decode(html: string): string {
  return html.replace(
    /&(?:amp|lt|gt|quot);/g,
    (entity) => ENTITIES[entity] ?? "",
  );
}

/** The text that GitHub looks for mentions and references in. */
function liveText(html: string): string {
  return decode(
    html
      .replace(/<code>[\s\S]*?<\/code>/g, "\u0000")
      .replace(/<[^>]*>/g, "\u0000"),
  );
}

function tagsOf(html: string): string[] {
  const tags = html.replace(/<code>[\s\S]*?<\/code>/g, "").match(/<[^>]*>/g);
  return [...new Set(tags ?? [])];
}

const LIVE = [
  /@[\w-]/,
  /#\d/,
  /\bgh-\d/i,
  /\b[0-9a-f]{7,40}\b/i,
  /https?:\/\/|ftp:\/\/|www\.|mailto:|xmpp:/i,
];

const ANSWER_TAG = /^<\/?(?:p|ul|ol|li|strong|em|ins)>$|^<ol start="\d+">$/;

function expectHarmless(html: string) {
  for (const tag of tagsOf(html)) expect(tag).toMatch(ANSWER_TAG);
  for (const pattern of LIVE) expect(liveText(html)).not.toMatch(pattern);
}

/** Nothing is live, and the parser finds each code piece whole. */
function expectSafe(answer: string) {
  const lines = readAnswer(answer);
  const html = render(linesToMarkdown(lines));
  expectHarmless(html);
  expect(codeOf(html)).toEqual(codeMeant(lines));
}

const HOSTILE: ReadonlyArray<[string, string]> = [
  ["a mention", "Hi @octocat, and @github/support."],
  ["an escaped mention", "\\@octocat"],
  ["a mention split by marks", "@**octocat** **@**octocat @<ins>octocat</ins>"],
  ["a mention in Chinese text", "请@octocat看#12和GH-3"],
  ["an entity mention", "&#64;octocat &commat;octocat &#x40;octocat"],
  ["a full-width mention", "＠octocat ＃12"],
  ["a mention after an invisible character", "\u200b@octocat @\u200boctocat"],
  [
    "an invisible character in a reference",
    "G\u200bH-1 G\u200dH-1 w\u00adww.x.test",
  ],
  ["issue references", "#1 GH-1 gh-22 octo/repo#1 (#4)."],
  ["escaped references", "\\#1 G\\H-1 GH\\-1"],
  ["commit references", "deadbeefcafe octo/repo@deadbee 1234567"],
  [
    "a commit that a joiner or a letter ends",
    "deadbee\u200dhttps x\u200ddeadbee deadbeeé deadbee\u2139",
  ],
  ["a split commit", "dead\\beef dead\u200bbeef"],
  ["GitHub addresses", "https://github.com/a/b/issues/1 github.com/a/b/pull/2"],
  [
    "bare addresses",
    "http://x.test www.x.test ftp://x.test a@x.test mailto:a@x.test",
  ],
  ["an address in angle brackets", "<https://x.test> <a@x.test>"],
  ["a link", "[safe](https://x.test) [safe](<https://x.test>)"],
  ["a link with a title", '[safe](https://x.test "title")'],
  ["a link to a person", "[me](<https://github.com/octocat>)"],
  ["a script address", "[me](<javascript:alert(1)>)"],
  ["a link inside a link", "[[a](<https://a.test>)](<https://b.test>)"],
  ["a mention in a label", "[@octocat #1](<https://x.test>)"],
  ["reference links", "[a][b] [b]\n\n[b]: https://x.test"],
  ["footnotes", "a[^1]\n\n[^1]: @octocat"],
  ["images", "![a](https://x.test/a.png) ![a](<https://x.test/a.png>) ![a][b]"],
  ["HTML", '<img src="https://x.test/a.png"><a href="https://x.test">a</a>'],
  [
    "HTML that opens a block",
    "<details open>\n<summary>x</summary>\n\n<table>",
  ],
  ["HTML that closes a block", "</details></ins></strong></p>"],
  ["comments", "<!-- hidden\n\n@octocat <!-- -->"],
  ["an open comment", "a <!--"],
  ["marks that never close", "<ins>**_ @octocat"],
  ["marks that cross", "**a _b** c_ <ins>d **e</ins> f**"],
  ["task lists", "- [ ] a\n- [x] b\n1. [ ] c"],
  ["headings", "# a\n## b\na\n===\nb\n---\nc\n-\nd\n- "],
  ["a forged section", "a\n\n### Technical details\n\n| App | 9 |"],
  ["tables", "| a | b |\n| --- | --- |\n| @octocat | #1 |\n\na\n:-\nb"],
  ["code fences", "```\n@octocat\n```\n~~~\n#1\n~~~"],
  ["an open fence", "a\n```"],
  ["indented code", "a\n\n     b\n\n\tc"],
  ["code spans", "`@octocat` ``a`b`` \\`#1\\` a`@b`c"],
  ["quotations and alerts", "> a\n> [!WARNING]\n> b"],
  ["thematic breaks", "***\n- - -\n___\n* * *"],
  ["carriage returns", "a\r# b\r\r@octocat\r\n> c"],
  ["other line ends", "a\u2028# b\u0085# c\u000b# d"],
  ["a backslash at the end", "a\\\nb\\"],
  ["double backslashes", "\\\\@octocat \\\\<b> \\\\[a](https://x.test)"],
  [
    "deep lists",
    "- a\n               - @b\n                  1. #1\n\n      c",
  ],
  ["a list in a list item", "- - # a\n- 1. b\n- > c"],
  ["a list number at the start", "a\n1) b\n+ c\n* d\n0000000001. e"],
  ["formulas", "$\\href{https://x.test}{a}$ $$a$$ $`a`$"],
  ["an emoji code", ":octocat: :+1:"],
  ["strikethrough", "~~a~~ ~b~"],
  ["a link with no label, then a mention", "[](<@octocat`y>)@user"],
  ["two links with no label", "[](<@octocat`y>)[](<z>)"],
  ["two addresses with no label", "[](<https://x.test/a`y>)[](<z>)"],
  ["a label that is the address", "[@a`b](<@a`b>)[#1](<#1>)@c"],
  ["two links beside a mark", "**[](<@a`b>)**[](<#1``>)_[](<`@c>)_[](<z>)"],
  ["marks around nothing", "[](<@a`b>)****[](<z>)__@c<ins></ins>[](<#1>)"],
  ["three links side by side", "[](<@a>)[](<`>)[](<@b``c>)"],
  ["a backtick before a code piece", "\\`[](<@a>) \\`\\`[](<@a`b>)\\`[](<z>)"],
  ["a backtick after a code piece", "[](<@a`b>)\\` [](<@a>)\\`\\`@b"],
  [
    "a backslash before a code piece",
    "\\\\[](<@a>) \\\\\\\\[](<@a`b>)\\[](<z>)",
  ],
  ["a backslash at the end of a code piece", "[](<@a\\>)[](<@b`\\>)@c"],
  ["code pieces at both ends of a line", "[](<```@a>)\n[](<@b```>)\n@c"],
  ["code pieces in a list", "- [](<@a``>)[](<``@b>)\n- `@c` \\`"],
];

/** Whole constructs: split by character, a link almost never forms again. */
const BUILDING_BLOCKS = [
  "[](<@a`b>)",
  "[](<https://x.test/`>)",
  "[](<``#1>)",
  "[](<z>)",
  "[](<`>)",
  "[@a`b](<@a`b>)",
  "[a](<@b>)",
  "@octocat",
  "#1",
  "\\`",
  "`",
  "``",
  "\\\\",
  "\\",
  "**",
  "_",
  "<ins>",
  "</ins>",
  "请",
  "(",
  ".",
  " ",
  "\n",
  "\n- ",
  "\n   1. ",
  "\r",
  "a",
];

describe("a hostile answer", () => {
  it.each(HOSTILE)("holds nothing live: %s", (_name, answer) => {
    expectSafe(answer);
  });

  it("holds nothing live in random mixes of the hostile pieces", () => {
    const letters = HOSTILE.flatMap(([, answer]) => answer.split(/(\s|\W)/));
    // A fixed seed, so a failure repeats.
    let seed = 7;
    const next = (below: number) => {
      seed = (seed * 48271) % 2147483647;
      return seed % below;
    };
    for (let round = 0; round < 3000; round += 1) {
      // One round of letters, one of whole constructs, and one of both.
      const parts = [
        letters,
        BUILDING_BLOCKS,
        [...letters, ...BUILDING_BLOCKS],
      ][round % 3] as string[];
      const answer = Array.from(
        { length: 1 + next(25) },
        () => parts[next(parts.length)],
      ).join("");
      expectSafe(answer);
    }
  });

  it("shows the address of a link, and not only its label", () => {
    expect(safe("[lanjut.org](<https://x.test/a?b=1&c>)")).toBe(
      "<p>lanjut.org (<code>https://x.test/a?b=1&amp;c</code>)</p>",
    );
  });

  it("reads the longest answers in little time", () => {
    const start = performance.now();
    for (const piece of ["_", "[", "[](<", "**_", "(", "`", "\\", "@ ", "- "]) {
      linesToMarkdown(readAnswer(piece.repeat(4000).slice(0, 4000)));
    }
    expect(performance.now() - start).toBeLessThan(1000);
  });
});

const EVIL =
  "@octocat #1 <img src=x>\r# a\n</details>\n\n| x | [a](https://x.test) `";

const DETAIL_KEYS = [
  "app",
  "platform",
  "browser",
  "os",
  "language",
  "page",
  "template",
  "font",
  "documentLanguage",
] as const;

const REPORTS: ReadonlyArray<FeedbackReport> = [
  {
    kind: "bug",
    title: EVIL,
    area: "pdf",
    steps: EVIL,
    expected: EVIL,
    actual: EVIL,
    frequency: "always",
    name: EVIL,
  },
  {
    kind: "idea",
    title: EVIL,
    area: "editor",
    goal: EVIL,
    idea: EVIL,
    workaround: EVIL,
    impact: "nice",
    name: EVIL,
  },
  {
    kind: "wording",
    area: "home",
    language: "en",
    current: EVIL,
    suggested: EVIL,
    note: EVIL,
    name: EVIL,
  },
];

describe("a report that is hostile in every field", () => {
  const details: FeedbackDetails = Object.fromEntries(
    DETAIL_KEYS.map((key) => [key, EVIL]),
  );
  const OWN_TAG =
    /^<\/?(?:p|strong|em|h3|hr|blockquote|details|summary|table|thead|tbody|tr|th|td)(?: \/)?>$/;

  it.each(REPORTS)("keeps the shape of a $kind issue", (report) => {
    const { body, title } = buildFeedbackIssue(report, details);
    const html = render(body);
    for (const tag of tagsOf(html)) expect(tag).toMatch(OWN_TAG);
    for (const pattern of LIVE) expect(liveText(html)).not.toMatch(pattern);
    expect(html.match(/<h3>/g)).toHaveLength(3);
    expect(html.match(/<details>/g)).toHaveLength(1);
    expect(html.match(/<\/details>/g)).toHaveLength(1);
    // The header row and nine details, with two cells each.
    expect(html.match(/<tr>/g)).toHaveLength(10);
    expect(html.match(/<td>/g)).toHaveLength(18);
    expect(title).not.toMatch(/[\r\n]/);
    for (const pattern of LIVE) {
      expect(title.replace(/`[^`]*`/g, "\u0000")).not.toMatch(pattern);
    }
  });

  it("keeps a wording quotation closed", () => {
    const html = render(buildFeedbackIssue(REPORTS[2], undefined).body);
    expect(html.match(/<blockquote>/g)).toHaveLength(2);
    const outside = html.replace(/<blockquote>[\s\S]*?<\/blockquote>/g, "");
    expect(outside.match(/octocat/g)).toHaveLength(2);
  });

  it("gives the email plain lines", () => {
    const { answers, sender } = buildFeedbackOutline(REPORTS[0], details);
    expect(sender).not.toMatch(/[\r\n]/);
    expect(answers[0]?.text).toBe(
      "@octocat #1 <img src=x>\n# a\n</details>\n\n| x | [a](https://x.test) `",
    );
  });
});

function text(value: string, ...marks: JSONContent["marks"] & object) {
  return { type: "text", text: value, marks };
}
function paragraph(...content: JSONContent[]) {
  return { type: "paragraph", content };
}
function item(...content: JSONContent[]) {
  return { type: "listItem", content };
}

const RICH: JSONContent = {
  type: "doc",
  content: [
    paragraph(
      text("Open "),
      text("Settings", { type: "bold" }),
      text(", then "),
      text("wait", { type: "italic" }),
      text(" and "),
      text("save", { type: "underline" }),
      text(". It is 100% * snake_case <b> & [x]."),
    ),
    {
      type: "orderedList",
      content: [
        item(paragraph(text("First")), {
          type: "bulletList",
          content: [item(paragraph(text("Nested")))],
        }),
        item(paragraph(text("Second"))),
      ],
    },
    paragraph(
      text("See "),
      text("my page", {
        type: "link",
        attrs: { href: "https://x.test/cv" },
      }),
      text("."),
    ),
    paragraph(text("- not a list")),
  ],
};

describe("an honest report", () => {
  it("keeps bold, italic, underline, lists, and links from the form", () => {
    expect(safe(richToMarkdown(RICH))).toBe(
      [
        "<p>Open <strong>Settings</strong>, then <em>wait</em> and <ins>save</ins>. It is 100% * snake_case &lt;b&gt; &amp; [x].</p>",
        "<ol>",
        "<li>First",
        "<ul>",
        "<li>Nested</li>",
        "</ul>",
        "</li>",
        "<li>Second</li>",
        "</ol>",
        "<p>See my page (<code>https://x.test/cv</code>).</p>",
        "<p>- not a list</p>",
      ].join("\n"),
    );
  });

  it("reads as plain text in the email", () => {
    expect(linesToText(readAnswer(richToMarkdown(RICH)))).toBe(
      [
        "Open Settings, then wait and save. It is 100% * snake_case <b> & [x].",
        "",
        "1. First",
        "  - Nested",
        "2. Second",
        "",
        "See my page (https://x.test/cv).",
        "",
        "- not a list",
      ].join("\n"),
    );
  });

  it("nests under a two-digit number", () => {
    const list = Array.from({ length: 10 }, (_, index) => `${index + 1}. a`);
    expect(safe([...list, "   - b"].join("\n"))).toContain(
      "<li>a\n<ul>\n<li>b</li>",
    );
  });

  it.each([
    ["多个字体。请“保存”吧，谢谢！", "多个字体。请“保存”吧，谢谢！"],
    [
      "C'est l’été : 10:30, 50 % de réduction.",
      "C'est l’été : 10:30, 50 % de réduction.",
    ],
    [
      "Version 1.8.4 on Windows 11 👍🏽 👩‍💻",
      "Version 1.8.4 on Windows 11 👍🏽 👩‍💻",
    ],
    ["می‌خواهم", "می‌خواهم"],
  ])("leaves %s as it is", (answer, shown) => {
    expect(safe(answer)).toBe(`<p>${shown}</p>`);
  });

  it("keeps bold beside Chinese punctuation", () => {
    expect(safe("请**“保存”**吧")).toBe("<p>请<strong>“保存”</strong>吧</p>");
  });

  it("writes a whole bug report, with the title, details, and name", () => {
    const report = feedbackReportSchema.parse({
      kind: "bug",
      title: "The PDF misses my photo",
      area: "pdf",
      steps: "Add a **photo**.",
      expected: "It shows.",
      actual: "No photo.",
      frequency: "always",
      name: "Zoë O'Neil",
    });
    expect(
      buildFeedbackIssue(report, { app: "1.8.4", browser: "Chrome 154" }),
    ).toEqual({
      title: "bug: The PDF misses my photo",
      labels: ["bug", "via app", "area: export"],
      body: `**Area:** PDF download · **Happens:** Every time

### What I did

Add a <strong>photo</strong>.

### What I expected

It shows.

### What happened instead

No photo.

<details>
<summary>Technical details</summary>

| | |
| --- | --- |
| App | 1.8.4 |
| Browser | Chrome 154 |

</details>

---

_Sent by **Zoë O'Neil** from the feedback form in the app, and filed on their behalf._`,
    });
  });
});

describe("safeInline and safeTitle", () => {
  it("keep a plain name and title", () => {
    expect(safeInline("Zoë O’Neil-李 Jr.")).toBe("Zoë O’Neil-李 Jr.");
    expect(safeTitle("Bold *text* in C++ <b>")).toBe("Bold *text* in C++ <b>");
  });

  it.each(["`@a`#1 请@a`#1请`@b", "\\@a` \\`@b\\` `` ```@c", "@a`b#1`@c``"])(
    "keep every code piece of %s whole",
    (value) => {
      const lines = readPlainText(value);
      const quoted = render(`> ${linesToMarkdown(lines)}`);
      expect(codeOf(quoted)).toEqual(codeMeant(lines));
      for (const html of [
        quoted,
        render(`by **${safeInline(value)}** from`),
        render(`| | |\n| --- | --- |\n| App | ${safeInline(value)} |`),
        render(safeTitle(value)),
      ]) {
        for (const pattern of LIVE) expect(liveText(html)).not.toMatch(pattern);
      }
    },
  );

  it("put a mention in a code span", () => {
    expect(safeInline("@octocat")).toBe("`@octocat`");
    expect(safeTitle("Ask `@octocat` about #1.")).toBe(
      "Ask '`@octocat`' about `#1`.",
    );
  });
});
