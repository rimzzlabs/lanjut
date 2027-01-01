import type { Application } from "@lanjut/resume";
import { describe, expect, it } from "vitest";
import { filterApplications } from "@/components/tracker/tracker-filter";

const job = (id: string, company: string) =>
  ({ id, role: "Ingénieur", company, stage: "applied" }) as Application;

describe("the search of the tracker", () => {
  const jobs = [job("a", "Société Nord"), job("b", "Contoso")];

  it("finds a job with or without the accents", () => {
    expect(filterApplications(jobs, "all", "societe")).toEqual([jobs[0]]);
    expect(filterApplications(jobs, "all", "INGÉNIEUR")).toEqual(jobs);
    expect(filterApplications(jobs, "offer", "societe")).toEqual([]);
  });
});
