import { createApplication } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import { trackerSheet } from "@/lib/tracker-sheet";

const JOB = { ...createApplication("p-1"), id: "job", role: "Engineer" };
const sheet = (selection: string, createdId = "", applications = [JOB]) =>
  trackerSheet({ applications, selection, createdId });

describe("the tracker sheet", () => {
  it("opens an empty form for a new job", () => {
    const state = sheet("new");
    expect(state).toMatchObject({ open: true, formKey: "new" });
    expect(O.isNone(state.application)).toBe(true);
  });

  it("keeps the form when the first save puts the id in the address", () => {
    expect(sheet("job", "job")).toMatchObject({ open: true, formKey: "new" });
    expect(sheet("job", "job", []).open).toBe(true);
  });

  it("opens the saved job after Back, which starts a new sheet", () => {
    expect(sheet("job")).toEqual({
      open: true,
      application: JOB,
      formKey: "job",
    });
  });

  it("is closed for no job and for a job that is gone", () => {
    expect(sheet("").open).toBe(false);
    expect(sheet("gone").open).toBe(false);
  });
});
