import { describe, expect, it } from "vitest";
import { parseResumeText } from "../src/import/parse";
import { tiptapToRichBlocks } from "../src/rich-content";
import { richBlocksToText } from "../src/rich-rows";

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

describe("a Chinese résumé", () => {
  const options = {
    title: "Import",
    language: "zh" as const,
    templateId: "awal",
  };

  it("reads the family name first and a Chinese place", () => {
    const { resume } = parseResumeText(
      ["林晓雯", "北京, 北京, 中国", "工作经历"].join("\n"),
      options,
    );
    const fields = resume.header.fields;
    expect([fields.lastName?.value, fields.firstName?.value]).toEqual([
      "林",
      "晓雯",
    ]);
    expect(fields.city?.value).toBe("北京");
  });

  it("joins a wrapped Chinese bullet with no space", () => {
    const text = [
      "林晓雯",
      "工作经历",
      "高级软件工程师 2022年3月 – 至今",
      "某某科技, 北京",
      "• 主导支付系统从单体架构迁移到类型化服务，生产故障",
      "减少 40%。",
      "• 搭建报表接口。",
    ].join("\n");
    const { resume } = parseResumeText(text, options);
    const section = resume.sections.find((item) => item.type === "experience");
    const field = section?.entries[0]?.fields.description;
    const value =
      field && typeof field.value !== "string" ? field.value : undefined;
    const lines = value ? richBlocksToText(tiptapToRichBlocks(value)) : [];
    expect(lines.join("\n")).toContain(
      "- 主导支付系统从单体架构迁移到类型化服务，生产故障减少 40%。\n- 搭建报表接口。",
    );
  });

  it("reads each entry's title, employer, and city, and each skill level", () => {
    const text = [
      "林晓雯",
      "工作经历",
      "高级软件工程师",
      "星河支付, 北京 2022年3月 – 至今",
      "• 主导支付系统迁移。",
      "软件工程师",
      "远景数据, 远程 2018年7月 – 2022年2月",
      "• 搭建报表接口。",
      "技能",
      "TypeScript 精通 Go 精通",
      "Kafka 与事件流 熟练",
    ].join("\n");
    const { resume } = parseResumeText(text, options, [], "ketat");
    const value = (field: unknown) =>
      (field as { value?: unknown } | undefined)?.value;
    const experience = resume.sections.find(
      (item) => item.type === "experience",
    );
    expect(
      experience?.entries.map((entry) => [
        value(entry.fields.title),
        value(entry.fields.company),
        value(entry.fields.location),
      ]),
    ).toEqual([
      ["高级软件工程师", "星河支付", "北京"],
      ["软件工程师", "远景数据", "远程"],
    ]);
    const skills = resume.sections.find((item) => item.type === "skills");
    expect(
      skills?.entries.map((entry) => [
        value(entry.fields.name),
        value(entry.fields.level),
      ]),
    ).toEqual([
      ["TypeScript", "Expert"],
      ["Go", "Expert"],
      ["Kafka 与事件流", "Advanced"],
    ]);
  });
});
