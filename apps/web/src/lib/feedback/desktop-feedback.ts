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
 * The longest report in Chinese is about 38 KB: three answers of 4000
 * characters, at three bytes each. The desktop app checks the same number, so
 * three full answers of emoji never leave it.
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

export interface DesktopFeedback {
  report: FeedbackReport;
  details: FeedbackDetails;
  issue: FeedbackIssue;
}

/**
 * The issue for a report from the desktop app. The app writes its long answers
 * in the same Markdown as the web form, so the same builder reads them, and
 * the same answers give the same issue. That builder takes every field as
 * hostile, which matters more here: no Turnstile check stands before it.
 */
export function buildDesktopFeedback(
  payload: DesktopFeedbackPayload,
): DesktopFeedback {
  const { report } = payload;
  const details: FeedbackDetails = { ...payload.details, platform: "Desktop" };
  return { report, details, issue: buildFeedbackIssue(report, details) };
}
