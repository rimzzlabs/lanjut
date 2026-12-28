import { describe, expect, it } from "vitest";
import { usableContactLabels } from "../src/contact-labels";
import { createEmptyHeader } from "../src/factory";
import {
  createHeaderLink,
  detectLinkPlatform,
  headerLinks,
  MAX_HEADER_LINKS,
} from "../src/header-links";

describe("detectLinkPlatform", () => {
  it("names the platform from the host, with or without www and scheme", () => {
    expect(detectLinkPlatform("https://www.linkedin.com/in/ana", "other")).toBe(
      "linkedin",
    );
    expect(detectLinkPlatform("github.com/ana", "other")).toBe("github");
  });

  it("gives the fallback for an unknown or empty address", () => {
    expect(detectLinkPlatform("ana.dev", "website")).toBe("website");
    expect(detectLinkPlatform("", "other")).toBe("other");
  });
});

describe("headerLinks", () => {
  it("keeps the links with an address, at most five", () => {
    const links = Array.from({ length: 7 }, (_, index) =>
      createHeaderLink("website", `site${index}.dev`),
    );
    const header = {
      ...createEmptyHeader(),
      links: [createHeaderLink("github", "  "), ...links],
    };
    expect(headerLinks(header)).toHaveLength(MAX_HEADER_LINKS);
    expect(headerLinks(header)[0]?.url).toBe("site0.dev");
  });
});

describe("usableContactLabels", () => {
  it("keeps the email label and the labels of links the header holds", () => {
    const link = createHeaderLink("linkedin", "linkedin.com/in/ana");
    const header = { ...createEmptyHeader(), links: [link] };
    const labels = usableContactLabels(
      { email: " Mail ", [link.id]: "LinkedIn", gone: "Old link" },
      header,
    );
    expect(labels).toEqual({ email: "Mail", [link.id]: "LinkedIn" });
  });

  it("drops an empty or too long label", () => {
    const header = createEmptyHeader();
    expect(usableContactLabels({ email: "   " }, header)).toEqual({});
    expect(usableContactLabels({ email: "x".repeat(41) }, header)).toEqual({});
  });
});
