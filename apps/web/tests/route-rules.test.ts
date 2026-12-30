import { describe, expect, it } from "vitest";
import { appPageFor, legacyTarget } from "../src/lib/route-rules";

function targetOf(address: string): string | null {
  const target = legacyTarget(new URL(address, "https://lanjut.org"));
  return target === null ? null : `${target.pathname}${target.search}`;
}

describe("legacyTarget", () => {
  it("forwards the old /platform addresses and keeps the rest of the query", () => {
    expect(targetOf("/platform")).toBe("/workspace");
    expect(targetOf("/id/platform/template?x=1")).toBe("/id/template?x=1");
    expect(targetOf("/platform/editor?id=abc&tab=style")).toBe(
      "/workspace/abc?tab=style",
    );
    expect(targetOf("/platform/editor/abc")).toBe("/workspace/abc");
  });

  it("forwards the old /editor addresses in each language", () => {
    expect(targetOf("/editor")).toBe("/workspace");
    expect(targetOf("/fr/editor/a%20b")).toBe("/fr/workspace/a%20b");
    expect(targetOf("/es/editor/abc")).toBe("/es/workspace/abc");
    expect(targetOf("/de/editor/abc")).toBe("/de/workspace/abc");
    expect(targetOf("/pt/editor/abc")).toBe("/pt/workspace/abc");
    expect(targetOf("/zh/editor/abc")).toBe("/zh/workspace/abc");
    expect(targetOf("/editor?id=abc")).toBe("/workspace/abc");
  });

  it("forwards the retired AI assistant guide to the guide index", () => {
    expect(targetOf("/guide/write-your-resume-with-ai")).toBe("/guide");
    expect(targetOf("/id/guide/write-your-resume-with-ai/")).toBe("/id/guide");
  });

  it("leaves a current address alone", () => {
    expect(targetOf("/workspace/abc")).toBeNull();
    expect(targetOf("/guide/ats-resume-examples")).toBeNull();
    expect(targetOf("/download")).toBeNull();
  });
});

describe("appPageFor", () => {
  it("serves /workspace/<id> with the workspace page of its language", () => {
    expect(appPageFor("/workspace/abc")).toBe("/workspace");
    expect(appPageFor("/id/workspace/abc/")).toBe("/id/workspace");
  });

  it("serves the cover letters of a résumé with the workspace page", () => {
    expect(appPageFor("/workspace/abc/letter")).toBe("/workspace");
    expect(appPageFor("/zh/workspace/abc/letter/def")).toBe("/zh/workspace");
  });

  it("gives null for a deeper path", () => {
    expect(appPageFor("/workspace/abc/other")).toBeNull();
    expect(appPageFor("/workspace/abc/letter/def/x")).toBeNull();
  });

  it("gives null for an address with its own file", () => {
    expect(appPageFor("/workspace")).toBeNull();
    expect(appPageFor("/template")).toBeNull();
  });
});
