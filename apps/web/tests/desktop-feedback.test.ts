import { readFileSync } from "node:fs";
import type { JSONContent } from "@tiptap/core";
import { micromark } from "micromark";
import { gfm, gfmHtml } from "micromark-extension-gfm";
import { describe, expect, it } from "vitest";
import {
  buildDesktopFeedback,
  DESKTOP_FEEDBACK_MAX_BYTES,
  desktopFeedbackPayloadSchema,
} from "../src/lib/feedback/desktop-feedback";
import { buildFeedbackIssue } from "../src/lib/feedback/feedback-issue";
import { richToMarkdown } from "../src/lib/feedback/feedback-markdown";
import { feedbackReportSchema } from "../src/lib/feedback/feedback-schema";

const PAYLOAD = {
  report: {
    kind: "bug",
    title: "The PDF misses my photo",
    area: "pdf",
    steps: "Add a photo.",
    expected: "The photo shows.",
    actual: "No photo.",
    frequency: "always",
    name: "",
  },
  details: { app: "2.0.0", os: "Windows 11" },
};

const WORDING = {
  kind: "wording",
  area: "editor",
  language: "en",
  current: "Save it",
  suggested: "Save",
  note: "",
  name: "",
};

function build(report: object, details: object = PAYLOAD.details) {
  return buildDesktopFeedback(
    desktopFeedbackPayloadSchema.parse({ report, details }),
  );
}

describe("desktopFeedbackPayloadSchema", () => {
  it("requires the version and the system", () => {
    const parse = (details: object) =>
      desktopFeedbackPayloadSchema.safeParse({ ...PAYLOAD, details }).success;
    expect(parse(PAYLOAD.details)).toBe(true);
    expect(parse({ app: "2.0.0" })).toBe(false);
    expect(parse({ app: " ", os: "Windows 11" })).toBe(false);
  });

  it("takes only a UUID as the id", () => {
    const parse = (id: string) =>
      desktopFeedbackPayloadSchema.safeParse({ ...PAYLOAD, id }).success;
    expect(parse("0b6f6f0e-54c4-4c55-9d0c-0f4d3f1f7a10")).toBe(true);
    expect(parse("again")).toBe(false);
  });

  it("counts characters as the app does, not UTF-16 units", () => {
    const parse = (count: number) =>
      desktopFeedbackPayloadSchema.safeParse({
        ...PAYLOAD,
        report: { ...PAYLOAD.report, title: "😀".repeat(count) },
      }).success;
    expect(parse(90)).toBe(true);
    expect(parse(91)).toBe(false);
  });

  it("leaves room for the longest valid report in three-byte text", () => {
    const long = "简".repeat(4000);
    const payload = {
      id: "0b6f6f0e-54c4-4c55-9d0c-0f4d3f1f7a10",
      report: {
        ...PAYLOAD.report,
        title: "简".repeat(90),
        name: "简".repeat(80),
        steps: long,
        expected: long,
        actual: long,
      },
      details: {
        app: "简".repeat(40),
        os: "简".repeat(60),
        language: "简".repeat(40),
        page: "简".repeat(60),
        template: "简".repeat(40),
        font: "简".repeat(60),
        documentLanguage: "简".repeat(40),
      },
    };
    expect(desktopFeedbackPayloadSchema.safeParse(payload).success).toBe(true);
    const bytes = new TextEncoder().encode(JSON.stringify(payload)).length;
    expect(bytes).toBeLessThan(DESKTOP_FEEDBACK_MAX_BYTES);
  });
});

describe("buildDesktopFeedback", () => {
  it("says that the report comes from the desktop app", () => {
    const { issue } = build(PAYLOAD.report, {
      ...PAYLOAD.details,
      platform: "Web",
    });
    expect(issue.title).toBe("bug: The PDF misses my photo");
    expect(issue.labels).toEqual(["bug", "via app", "area: export"]);
    expect(issue.body).toContain("| App | 2.0.0 |");
    expect(issue.body).toContain("| Platform | Desktop |");
    expect(issue.body).toContain("| System | Windows 11 |");
    expect(issue.body).toContain("Sent anonymously");
  });

  it("says when the person shares no details", () => {
    const shared = { app: "Not shared", os: "Not shared" };
    const { body } = build(PAYLOAD.report, shared).issue;
    expect(body).toContain("| App | Not shared |");
    expect(body).toContain("| System | Not shared |");
  });

  it("keeps the title on one line", () => {
    expect(build({ ...PAYLOAD.report, title: "a\nb" }).issue.title).toBe(
      "bug: a b",
    );
  });
});

interface Sent {
  /** The request body, byte for byte. */
  body: string;
  /** What the person wrote, by field, when the answers have formatting. */
  docs: Record<string, JSONContent> | null;
  /** The issue that the app builds for its own preview. */
  issue: { title: string; labels: string[]; body: string };
}

// The Rust code of the desktop app wrote each line of this file.
const SENT: Sent[] = readFileSync(
  new URL("./fixtures/desktop-feedback.txt", import.meta.url),
  "utf8",
)
  .trim()
  .split("\n")
  .map((line) => JSON.parse(line));

describe("the request bodies of the desktop app", () => {
  it("become the issue that the app shows before it sends", () => {
    for (const sent of SENT) {
      const payload = desktopFeedbackPayloadSchema.parse(JSON.parse(sent.body));
      expect(buildDesktopFeedback(payload).issue).toEqual(sent.issue);
    }
  });

  it("become the issue of the web form for the same answers", () => {
    const formatted = SENT.filter((sent) => sent.docs);
    expect(formatted.length).toBeGreaterThan(5);
    for (const sent of formatted) {
      const payload = desktopFeedbackPayloadSchema.parse(JSON.parse(sent.body));
      const answers = Object.entries(sent.docs ?? {}).map(([field, doc]) => [
        field,
        richToMarkdown(doc),
      ]);
      const report = feedbackReportSchema.parse({
        ...payload.report,
        ...Object.fromEntries(answers),
      });
      const details = { ...payload.details, platform: "Desktop" };
      expect(buildDesktopFeedback(payload).issue).toEqual(
        buildFeedbackIssue(report, details),
      );
    }
  });
});

describe("a hostile report", () => {
  /** What GitHub reads in the body, with each code span taken out. */
  function liveHtml(body: string): string {
    const html = micromark(body, {
      allowDangerousHtml: true,
      extensions: [gfm()],
      htmlExtensions: [gfmHtml()],
    });
    return html.replace(/<code>[\s\S]*?<\/code>/g, "");
  }

  const tagsOf = (html: string) =>
    (html.match(/<\/?[a-z]+\d?/g) ?? []).sort().join(" ");

  it.each([
    ["a mention", "@octocat \\@octocat &#64;octocat"],
    ["an issue link", "#12 GH-12 rimzzlabs/lanjut#12 deadbeefcafe"],
    ["an address", "https://github.com/a/b/issues/1 www.x.test a@x.test"],
    ["a link", "[a](https://x.test) [a](<https://x.test>) <https://x.test>"],
    ["an image", "![a](https://x.test/a.png) ![a](<https://x.test/a.png>)"],
    ["raw HTML", '<img src="https://x.test/a.png"><a href="x">a</a><!--'],
    ["the end of a block", "</details></strong></p> ``` ~~~ | a |"],
    ["a code block", "```\n@octocat\n```\n    #12"],
    ["a line end of another kind", "a\r@octocat\u2028#12\r\n# b"],
  ])("cannot put %s into the issue", (_name, text) => {
    const short = text.slice(0, 80);
    const reports = [
      { kind: "bug", title: short, steps: text, expected: text, actual: text },
      { kind: "idea", title: short, goal: text, idea: text, workaround: text },
      { ...WORDING, current: text, suggested: text, note: text },
    ];
    for (const report of reports) {
      const common = { area: "pdf", frequency: "once", impact: "nice" };
      const details = { app: text.slice(0, 40), os: text.slice(0, 60) };
      const { issue } = build({ ...common, ...report, name: short }, details);
      const html = liveHtml(issue.body);
      expect(html).not.toMatch(/@\w|#\d|GH-\d|deadbee|:\/\/|www\./i);
      expect(tagsOf(html)).not.toMatch(/<(?:a|img|pre|del|input)\b/);
      expect(html.match(/<h3>/g)).toHaveLength(3);
      expect(html.match(/<\/?details>/g)).toHaveLength(2);
      expect(issue.title.replace(/`[^`]*`/g, "")).not.toMatch(
        /@\w|#\d|GH-\d|:\/\/|\n/i,
      );
    }
  });
});
