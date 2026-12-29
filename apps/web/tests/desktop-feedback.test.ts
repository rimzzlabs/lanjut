import { describe, expect, it } from "vitest";
import {
  buildDesktopFeedback,
  DESKTOP_FEEDBACK_MAX_BYTES,
  desktopFeedbackPayloadSchema,
  literalBlock,
  plainLine,
} from "../src/lib/feedback/desktop-feedback";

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

describe("literalBlock", () => {
  it("uses a fence that the text cannot close", () => {
    expect(literalBlock("a\n````\n@someone")).toBe(
      "`````text\na\n````\n@someone\n`````",
    );
  });

  it("breaks a long line at a space and loses no word", () => {
    const text = "word ".repeat(60).trim();
    const lines = literalBlock(text).split("\n").slice(1, -1);
    expect(Math.max(...lines.map((line) => line.length))).toBeLessThan(101);
    expect(lines.join(" ")).toBe(text);
  });

  it("stays empty for an empty answer", () => {
    expect(literalBlock("  ")).toBe("");
  });
});

describe("plainLine", () => {
  it("keeps names and versions", () => {
    expect(plainLine("Zoë O’Neil-李 Jr.")).toBe("Zoë O’Neil-李 Jr.");
    expect(plainLine("macOS 15.1 (arm64)")).toBe("macOS 15.1 (arm64)");
  });

  it("drops what GitHub reads as a mention, a reference, or a link", () => {
    expect(plainLine("@octocat a/b#1 https://x.test WWW.x.test")).toBe(
      "octocat a b 1 https x.test www x.test",
    );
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

  it("puts every answer of an idea in a code block", () => {
    const { issue } = build({
      kind: "idea",
      title: "Dark paper",
      area: "preview",
      goal: "@a",
      idea: "<img src=x>",
      workaround: "[b](https://x.test)",
      impact: "nice",
      name: "",
    });
    expect(issue.body).toContain("```text\n@a\n```");
    expect(issue.body).toContain("```text\n<img src=x>\n```");
    expect(issue.body).toContain("```text\n[b](https://x.test)\n```");
  });

  it("keeps a wording report inside its quotation", () => {
    const { issue } = build({ ...WORDING, current: "One\r@someone\r\ntwo" });
    expect(issue.title).toBe('wording: "One @someone two"');
    expect(issue.body).toContain("> ```text\n> One\n> @someone\n> two\n> ```");
    expect(issue.body).not.toContain("\r");
  });

  it("keeps the title on one line", () => {
    expect(build({ ...PAYLOAD.report, title: "a\nb" }).issue.title).toBe(
      "bug: a b",
    );
  });
});
