import { describe, expect, it } from "vitest";
import { feedbackReportSchema } from "../src/lib/feedback/feedback-schema";

const BUG = {
  kind: "bug",
  title: "The PDF misses my photo",
  area: "pdf",
  steps: "Add a photo, then download the PDF.",
  expected: "The photo shows.",
  actual: "No photo.",
  frequency: "always",
  name: "",
};

describe("feedbackReportSchema", () => {
  it("accepts a complete bug report and trims its text", () => {
    const result = feedbackReportSchema.safeParse({ ...BUG, title: "  Hi  " });
    expect(result.success).toBe(true);
    if (result.success && result.data.kind === "bug") {
      expect(result.data.title).toBe("Hi");
    }
  });

  it("refuses an empty required field with its message key", () => {
    const result = feedbackReportSchema.safeParse({ ...BUG, steps: "   " });
    expect(result.success).toBe(false);
    if (!result.success) {
      expect(result.error.issues[0]?.message).toBe("feedbackRequired");
    }
  });

  it("refuses the desktop area, which went with the desktop app", () => {
    expect(
      feedbackReportSchema.safeParse({ ...BUG, area: "desktop" }).success,
    ).toBe(false);
  });
});
