import { describe, expect, it } from "vitest";
import { parseResumeText } from "../src/import/parse";
import { richBlocksToText, tiptapToRichBlocks } from "../src/rich-content";

const OPTIONS = {
  title: "Import",
  language: "de" as const,
  templateId: "awal",
};

function experienceText(text: string): string {
  const { resume } = parseResumeText(text, OPTIONS);
  const section = resume.sections.find((item) => item.type === "experience");
  const entry = section?.entries[0];
  const field = entry?.fields.description;
  if (!field) return "";
  if (typeof field.value === "string") return field.value;
  return richBlocksToText(tiptapToRichBlocks(field.value)).join("\n");
}

describe("wrapped lines in a German résumé", () => {
  it("keeps a bullet whole when it wraps at a capitalized noun", () => {
    const text = [
      "Lena Schneider",
      "Berufserfahrung",
      "Softwareentwicklerin Jan 2020 – heute",
      "Initech, Hamburg",
      "• Migration eines Monolithen mit einem Rückgang der",
      "Produktionsstörungen um 40 %.",
      "• Aufbau der Reporting-API.",
    ].join("\n");
    expect(experienceText(text)).toContain(
      "Rückgang der Produktionsstörungen um 40 %.",
    );
  });

  it("keeps a hyphen that a capital follows, and never joins a heading", () => {
    const text = [
      "Lena Schneider",
      "• Berlin, Deutschland",
      "Profil",
      "Entwicklerin für Webdienste.",
      "Berufserfahrung",
      "Softwareentwicklerin Jan 2020 – heute",
      "Initech, Hamburg",
      "• Pflege der Bereitschafts-",
      "Handbücher.",
    ].join("\n");
    const { resume } = parseResumeText(text, OPTIONS);
    const summary = resume.sections.find((item) => item.type === "summary");
    expect(summary?.entries.length).toBe(1);
    expect(experienceText(text)).toContain("Bereitschafts-Handbücher.");
  });

  it("keeps a capitalized line apart in an English résumé", () => {
    const text = [
      "John Doe",
      "Experience",
      "Software Engineer Jan 2020 – Present",
      "Initech, Hamburg",
      "• Led the move to typed services",
      "Built the reporting API.",
    ].join("\n");
    expect(experienceText(text)).not.toContain("services Built");
  });
});
