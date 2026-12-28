import { describe, expect, it } from "vitest";
import { alternatesOf, defaultAlternateOf, publicPath } from "../src/lib/seo";

describe("publicPath", () => {
  it("names the address that answers 200, not the built file", () => {
    expect(publicPath("/feedback.html")).toBe("/feedback");
    expect(publicPath("/id/index.html")).toBe("/id");
    expect(publicPath("/id/")).toBe("/id");
    expect(publicPath("/")).toBe("/");
  });
});

describe("alternatesOf", () => {
  it("lists the page in every language, English first", () => {
    expect(alternatesOf("/template")).toEqual([
      { hreflang: "en", href: "https://lanjut.org/template" },
      { hreflang: "id", href: "https://lanjut.org/id/template" },
      { hreflang: "fr", href: "https://lanjut.org/fr/template" },
      { hreflang: "es", href: "https://lanjut.org/es/template" },
      { hreflang: "de", href: "https://lanjut.org/de/template" },
      { hreflang: "pt", href: "https://lanjut.org/pt/template" },
      { hreflang: "zh", href: "https://lanjut.org/zh/template" },
    ]);
    expect(defaultAlternateOf("/template")).toBe("https://lanjut.org/template");
  });
});
