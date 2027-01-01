import { A, pipe } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import {
  type FeedbackFormReport,
  type FeedbackFormValues,
  toFeedbackReport,
} from "@/lib/feedback/feedback-form";
import { buildFeedbackIssue } from "@/lib/feedback/feedback-issue";
import {
  readAnswer,
  readPlainText,
  type SafeLine,
} from "@/lib/feedback/feedback-safe-text";
import type { FeedbackReport } from "@/lib/feedback/feedback-schema";
import { FeedbackSafeLines } from "./feedback-safe-lines";

interface PreviewSection {
  key: string;
  label: string;
  lines: ReadonlyArray<SafeLine>;
}

function sectionsOf(
  report: FeedbackReport,
  t: (key: string) => string,
): ReadonlyArray<PreviewSection> {
  const answer = (key: string, labelKey: string, markdown: string) => ({
    key,
    label: t(labelKey),
    lines: readAnswer(markdown),
  });
  const quotation = (key: string, text: string) => ({
    key,
    label: t(key),
    lines: readPlainText(text),
  });
  switch (report.kind) {
    case "bug":
      return [
        answer("steps", "stepsField", report.steps),
        answer("expected", "expected", report.expected),
        answer("actual", "actual", report.actual),
      ];
    case "idea":
      return [
        answer("goal", "goal", report.goal),
        answer("idea", "idea", report.idea),
        answer("workaround", "workaround", report.workaround),
      ];
    case "wording":
      return [
        quotation("current", report.current),
        quotation("suggested", report.suggested),
        answer("note", "note", report.note),
      ];
  }
}

function hasText(section: PreviewSection): boolean {
  return A.some(section.lines, (line) => A.isNotEmpty(line.segments));
}

/**
 * The report as it goes to GitHub: the title it will carry and each answer,
 * read by the same code that writes the issue, so the reporter sees what
 * becomes public.
 */
export function FeedbackReportPreview(props: { values: FeedbackFormValues }) {
  const t = useTranslations("feedback");
  // The form only reaches this step with the fields of its kind valid.
  const report = toFeedbackReport(props.values as FeedbackFormReport);
  const issue = buildFeedbackIssue(report, undefined);

  return (
    <section className="flex flex-col gap-3">
      <h3 className="text-sm font-medium">{t("previewTitle")}</h3>
      <div className="flex flex-col gap-4 rounded-xl bg-muted/40 p-4 ring-1 ring-foreground/10">
        <p className="font-medium">{issue.title}</p>
        {pipe(sectionsOf(report, t), A.filter(hasText)).map((section) => (
          <div key={section.key} className="flex flex-col gap-1">
            <span className="text-xs font-medium text-muted-foreground">
              {section.label}
            </span>
            <FeedbackSafeLines lines={section.lines} />
          </div>
        ))}
      </div>
    </section>
  );
}
