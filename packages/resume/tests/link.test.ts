import { describe, expect, it } from "vitest";
import { safeHref } from "../src/link";

describe("safeHref", () => {
  it("keeps http, https, mailto, and tel as they are", () => {
    expect(safeHref("https://lanjut.org")).toBe("https://lanjut.org");
    expect(safeHref("http://example.com")).toBe("http://example.com");
    expect(safeHref("mailto:ana@example.com")).toBe("mailto:ana@example.com");
    expect(safeHref("tel:+62123")).toBe("tel:+62123");
  });

  it("adds https to a bare address", () => {
    expect(safeHref("  github.com/ana ")).toBe("https://github.com/ana");
  });

  it("gives nothing for an empty value or another scheme", () => {
    expect(safeHref("   ")).toBeUndefined();
    expect(safeHref("javascript:alert(1)")).toBeUndefined();
    expect(safeHref("data:text/html,hi")).toBeUndefined();
  });
});
