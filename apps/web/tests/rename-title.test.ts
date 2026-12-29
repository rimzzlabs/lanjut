import { describe, expect, it } from "vitest";
import { createResumeTitleSchema } from "@/lib/forms/resume";
import { renameStep } from "@/lib/rename-title";

const schema = createResumeTitleSchema((key) => key);
const step = (text: string) =>
  renameStep({ text, current: "Designer", schema });

describe("renameStep", () => {
  it("keeps the old name for an empty or an unchanged one", () => {
    expect(step("")).toEqual({ kind: "keep" });
    expect(step("   ")).toEqual({ kind: "keep" });
    expect(step(" Designer ")).toEqual({ kind: "keep" });
  });

  it("trims a new name", () => {
    expect(step("  Lead designer ")).toEqual({
      kind: "rename",
      title: "Lead designer",
    });
  });

  it("says why a name is refused", () => {
    expect(step("CV")).toEqual({ kind: "invalid", message: "titleMin" });
    expect(step("x".repeat(101))).toEqual({
      kind: "invalid",
      message: "titleMax",
    });
  });

  it("keeps an old name that breaks the rules when nothing changed", () => {
    expect(renameStep({ text: "CV", current: "CV", schema })).toEqual({
      kind: "keep",
    });
  });
});
