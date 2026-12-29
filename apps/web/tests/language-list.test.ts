import { routing } from "@lanjut/i18n/routing";
import { describe, expect, it } from "vitest";
import { splitLanguages } from "@/lib/language-list";

describe("splitLanguages", () => {
  it("puts the page's language first and keeps the order of the others", () => {
    expect(splitLanguages(["en", "id", "fr", "es", "de"], "de")).toEqual({
      shown: ["de", "en", "id"],
      rest: ["fr", "es"],
    });
  });

  it("keeps the order when the page's language is already first", () => {
    expect(splitLanguages(["en", "id", "fr", "es"], "en")).toEqual({
      shown: ["en", "id", "fr"],
      rest: ["es"],
    });
  });

  it("leaves nothing over for a short list", () => {
    expect(splitLanguages(["en", "id", "fr"], "fr")).toEqual({
      shown: ["fr", "en", "id"],
      rest: [],
    });
    expect(splitLanguages(["en"], "en")).toEqual({ shown: ["en"], rest: [] });
  });

  it("holds every language of the site once, on every page", () => {
    for (const locale of routing.locales) {
      const { shown, rest } = splitLanguages(routing.locales, locale);
      expect(shown[0]).toBe(locale);
      expect([...shown, ...rest].sort()).toEqual([...routing.locales].sort());
    }
  });
});
