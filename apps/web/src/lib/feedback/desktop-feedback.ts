import { A, pipe, S } from "@mobily/ts-belt";
import { z } from "zod";
import { buildFeedbackIssue, type FeedbackIssue } from "./feedback-issue";
import {
  type FeedbackDetails,
  type FeedbackReport,
  feedbackDetailsSchema,
  feedbackReportSchema,
} from "./feedback-schema";

export const DESKTOP_FEEDBACK_PATH = "/api/feedback/desktop";

/**
 * The longest valid report is about 38 KB: three answers of 4000 characters,
 * at three bytes each in Chinese.
 */
export const DESKTOP_FEEDBACK_MAX_BYTES = 40 * 1024;

/** Every code that the desktop endpoint can answer with an error. */
export type DesktopFeedbackCode =
  | "feedback-disabled"
  | "method-not-allowed"
  | "unsupported-media-type"
  | "payload-too-large"
  | "invalid-payload"
  | "id-reused"
  | "in-progress"
  | "rate-limited"
  | "daily-limit"
  | "github-error"
  | "github-unconfirmed"
  | "limiter-unavailable";

const details = feedbackDetailsSchema.shape;

/**
 * Wire format for POST /api/feedback/desktop. The version and the system are
 * required, and the platform is not the sender's to choose.
 */
export const desktopFeedbackPayloadSchema = z.object({
  id: z.uuid().toLowerCase().optional(),
  report: feedbackReportSchema,
  details: feedbackDetailsSchema
    .omit({ browser: true, platform: true })
    .extend({
      app: details.app.unwrap().trim().min(1),
      os: details.os.unwrap().trim().min(1),
    }),
});
export type DesktopFeedbackPayload = z.infer<
  typeof desktopFeedbackPayloadSchema
>;

const WRAP_AT = 100;

function wrapLine(line: string): string {
  return S.replaceByRe(line, /(.{60,100}) (?=\S)/g, "$1\n");
}

function longestBacktickRun(text: string): number {
  return pipe(
    [...text.matchAll(/`+/g)],
    A.map((run) => run[0].length),
    A.reduce(0, (longest, length) => Math.max(longest, length)),
  );
}

/**
 * An anonymous answer as a code block. GitHub reads no mention, issue
 * reference, link, image, HTML, or Markdown inside one, so the text cannot
 * notify a person or change the rest of the issue. A lone carriage return
 * also ends a line in Markdown, so it becomes a line feed: otherwise it could
 * leave the quotation that a wording report puts around the block. A code
 * block does not wrap on GitHub, so long lines break at a space.
 */
export function literalBlock(text: string): string {
  const plain = pipe(text, S.replaceByRe(/\r\n?/g, "\n"), S.trim);
  if (S.isEmpty(plain)) return "";
  const lines = pipe(
    S.split(plain, "\n"),
    A.map((line) => (S.length(line) > WRAP_AT ? wrapLine(line) : line)),
    A.join("\n"),
  );
  const fence = "`".repeat(Math.max(3, longestBacktickRun(plain) + 1));
  return `${fence}text\n${lines}\n${fence}`;
}

/**
 * A name or a detail with only the characters it needs. Escaping does not stop
 * GitHub from reading "@name", "#1", or an address, so those characters go.
 */
export function plainLine(text: string): string {
  return pipe(
    text,
    S.replaceByRe(/[^\p{L}\p{M}\p{N} .,'’()&+-]/gu, " "),
    S.replaceByRe(/www\./gi, "www "),
    S.replaceByRe(/\s+/g, " "),
    S.trim,
  );
}

function withLiteralAnswers(report: FeedbackReport): FeedbackReport {
  switch (report.kind) {
    case "bug":
      return {
        ...report,
        steps: literalBlock(report.steps),
        expected: literalBlock(report.expected),
        actual: literalBlock(report.actual),
      };
    case "idea":
      return {
        ...report,
        goal: literalBlock(report.goal),
        idea: literalBlock(report.idea),
        workaround: literalBlock(report.workaround),
      };
    case "wording":
      return {
        ...report,
        current: literalBlock(report.current),
        suggested: literalBlock(report.suggested),
        note: literalBlock(report.note),
      };
  }
}

export interface DesktopFeedback {
  report: FeedbackReport;
  details: FeedbackDetails;
  issue: FeedbackIssue;
}

/**
 * The issue for a report from the desktop app, from the same builder as the
 * web form. The desktop app sends plain text, not Markdown, and no Turnstile
 * check stands before it, so nothing in it reaches GitHub as formatting.
 */
export function buildDesktopFeedback(
  payload: DesktopFeedbackPayload,
): DesktopFeedback {
  const sent = payload.details;
  const report = { ...payload.report, name: plainLine(payload.report.name) };
  const facts: FeedbackDetails = {
    app: plainLine(sent.app),
    platform: "Desktop",
    os: plainLine(sent.os),
    language: plainLine(sent.language ?? ""),
    page: plainLine(sent.page ?? ""),
    template: plainLine(sent.template ?? ""),
    font: plainLine(sent.font ?? ""),
    documentLanguage: plainLine(sent.documentLanguage ?? ""),
  };
  const { title, labels } = buildFeedbackIssue(report, facts);
  const { body } = buildFeedbackIssue(withLiteralAnswers(report), facts);
  return {
    report,
    details: facts,
    issue: { title: S.replaceByRe(title, /\s+/g, " "), labels, body },
  };
}
