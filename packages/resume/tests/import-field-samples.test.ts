import { describe, expect, it } from "vitest";
import { headerLinks } from "../src/header-links";
import { parseResumeText } from "../src/import/parse";
import { tiptapToRichBlocks } from "../src/rich-content";
import { richBlocksToText } from "../src/rich-rows";
import type { Entry, Field, Resume, Section } from "../src/types";

const OPTIONS = {
  title: "Import",
  language: "en" as const,
  templateId: "awal",
};

function parse(
  lines: ReadonlyArray<string>,
  styles: Readonly<Record<string, string>> = {},
): Resume {
  return parseResumeText(lines.join("\n"), OPTIONS, [], "awal", styles).resume;
}

function textOf(field: Field | undefined): string {
  if (!field) return "";
  if (field.kind === "plain") return field.value;
  return richBlocksToText(tiptapToRichBlocks(field.value)).join("\n");
}

function sectionsOf(resume: Resume, type: string): ReadonlyArray<Section> {
  return resume.sections.filter((section) => section.type === type);
}

function entriesOf(resume: Resume, type: string): ReadonlyArray<Entry> {
  return sectionsOf(resume, type).flatMap((section) => section.entries);
}

function fieldsOf(entry: Entry | undefined): Record<string, string> {
  if (!entry) return {};
  return Object.fromEntries(
    Object.entries(entry.fields)
      .map(([key, field]) => [key, textOf(field)] as const)
      .filter(([, text]) => text !== ""),
  );
}

const HEAD = ["Maya Brennan", "EXPERIENCE", "Designer Jan 2020 – Present"];

describe("custom sections from a PDF", () => {
  it("reads a dated custom section as a list of entries", () => {
    const resume = parse([
      ...HEAD,
      "Studio Elbe, Hamburg",
      "AWARDS",
      "Gold Award, Packaging Design 2023 – 2023",
      "Midwest Design Awards",
      "Chosen from 310 entries.",
      "Emerging Designer of the Year 2019 – 2019",
      "Chicago Creative Guild",
    ]);
    const [awards] = sectionsOf(resume, "custom");
    expect(awards?.variant).toBe("list");
    expect(awards?.entries.map(fieldsOf)).toEqual([
      {
        title: "Gold Award, Packaging Design",
        subtitle: "Midwest Design Awards",
        startDate: "2023",
        endDate: "2023",
        description: "Chosen from 310 entries.",
      },
      {
        title: "Emerging Designer of the Year",
        subtitle: "Chicago Creative Guild",
        startDate: "2019",
        endDate: "2019",
      },
    ]);
  });

  it("keeps a custom section with no dates as one block of text", () => {
    const resume = parse([
      ...HEAD,
      "INTERESTS",
      "Letterpress and trail running.",
    ]);
    const [interests] = sectionsOf(resume, "custom");
    expect(interests?.variant).toBe("rich");
    expect(textOf(interests?.entries[0]?.fields.body)).toBe(
      "Letterpress and trail running.",
    );
  });

  it("keeps a wrapped title with the dates printed below it", () => {
    const resume = parse([
      ...HEAD,
      "PUBLICATIONS",
      "Sensor networks for continuous stream chemistry: lessons from three",
      "field seasons",
      "2023 – 2023",
      "Environmental Monitoring and Methods",
      "Wildfire effects on nitrate export 2024 – 2024",
      "Journal of Hydrology",
    ]);
    expect(entriesOf(resume, "custom").map(fieldsOf)).toEqual([
      {
        title:
          "Sensor networks for continuous stream chemistry: lessons from three field seasons",
        subtitle: "Environmental Monitoring and Methods",
        startDate: "2023",
        endDate: "2023",
      },
      {
        title: "Wildfire effects on nitrate export",
        subtitle: "Journal of Hydrology",
        startDate: "2024",
        endDate: "2024",
      },
    ]);
  });
});

describe("section headings from a PDF", () => {
  it("takes an unknown title-case line set like the known headings", () => {
    const heading = "f1 12";
    const resume = parse(
      [
        "Maya Brennan",
        "Experience",
        "Designer Jan 2020 – Present",
        "Studio Elbe, Hamburg",
        "• Led 4 rebrands for regional retailers.",
        "Publications and Talks",
        "Forecasting Hierarchies at Scale Mar 2022 – Mar 2022",
        "Data Science Meetup Austin",
      ],
      {
        "Maya Brennan": "f1 18",
        Experience: heading,
        "Publications and Talks": heading,
        "Designer Jan 2020 – Present": "f2 9",
        "Studio Elbe, Hamburg": "f3 9",
        "• Led 4 rebrands for regional retailers.": "f3 9",
        "Forecasting Hierarchies at Scale Mar 2022 – Mar 2022": "f2 9",
        "Data Science Meetup Austin": "f3 9",
      },
    );
    expect(sectionsOf(resume, "custom").map((s) => s.title)).toEqual([
      "Publications and Talks",
    ]);
  });

  it("does not start a section at a heading word set like body text", () => {
    const resume = parse(
      [
        ...HEAD,
        "Studio Elbe, Hamburg",
        "CERTIFICATES",
        "Qualified Teacher Status",
        "Department for Education",
        "Safeguarding Lead Training",
        "Yorkshire Teaching Partnership",
      ],
      {
        EXPERIENCE: "f1 10.5",
        CERTIFICATES: "f1 10.5",
        "Qualified Teacher Status": "f3 9",
        "Department for Education": "f3 9",
      },
    );
    expect(entriesOf(resume, "certifications").map(fieldsOf)).toEqual([
      { name: "Qualified Teacher Status", issuer: "Department for Education" },
      {
        name: "Safeguarding Lead Training",
        issuer: "Yorkshire Teaching Partnership",
      },
    ]);
    expect(entriesOf(resume, "education")).toEqual([]);
  });

  it("reads field names of a section, but only as the whole line", () => {
    const resume = parse([
      ...HEAD,
      "• Ran Paid Social Campaigns for 4 brands.",
      "SELECTED WORK",
      "Harbor Coffee Rebrand 2023 – 2023",
      "Lead designer",
    ]);
    expect(entriesOf(resume, "projects").map((e) => fieldsOf(e).title)).toEqual(
      ["Harbor Coffee Rebrand"],
    );
  });
});

describe("company lines from a PDF", () => {
  function placeOf(subtitle: string): Record<string, string> {
    const { company, location } = fieldsOf(
      entriesOf(parse([...HEAD, subtitle]), "experience")[0],
    );
    return { company: company ?? "", location: location ?? "" };
  }

  it("takes a region code that is also a company suffix as a place", () => {
    expect(placeOf("Cherry Creek Community Hospital, Denver, CO")).toEqual({
      company: "Cherry Creek Community Hospital",
      location: "Denver, CO",
    });
    expect(placeOf("Acme Supply, Co.")).toEqual({
      company: "Acme Supply, Co.",
      location: "",
    });
  });

  it("takes a city alone, and places that start with an accent", () => {
    expect(placeOf("Agencia Palermo, Buenos Aires")).toEqual({
      company: "Agencia Palermo",
      location: "Buenos Aires",
    });
    expect(placeOf("Colegio Santa Teresa, Ñuñoa, Chile")).toEqual({
      company: "Colegio Santa Teresa",
      location: "Ñuñoa, Chile",
    });
  });

  it("keeps the part of an institution with its name", () => {
    expect(
      placeOf("Unicamp, Instituto de Geociências, Campinas, Brasil"),
    ).toEqual({
      company: "Unicamp, Instituto de Geociências",
      location: "Campinas, Brasil",
    });
  });
});

describe("header and lines from a PDF", () => {
  it("keeps the header links in the order the PDF prints them", () => {
    const resume = parse([
      "Grace Whitfield",
      "scholar.google.com/citations?user=gw | orcid.org/0000-0002-4417-0583 | gracewhitfield.example.com",
      "Portland, Oregon",
      "EXPERIENCE",
      "Researcher Jan 2020 – Present",
    ]);
    expect(headerLinks(resume.header).map((link) => link.platform)).toEqual([
      "scholar",
      "orcid",
      "website",
    ]);
  });

  it("takes the place over a headline that reads like one", () => {
    const resume = parse([
      "Grace Whitfield",
      "Postdoctoral Researcher, Environmental Science",
      "grace@example.com | Portland, Oregon, United States",
      "EXPERIENCE",
      "Researcher Jan 2020 – Present",
    ]);
    expect(textOf(resume.header.fields.jobTitle)).toBe(
      "Postdoctoral Researcher, Environmental Science",
    );
    expect(textOf(resume.header.fields.city)).toBe("Portland");
  });

  it("joins a capitalized line set like the bullet, never a title", () => {
    const resume = parse(
      [
        ...HEAD,
        "Northfield Logistics, Indianapolis, IN",
        "• Automated the monthly data pull through",
        "SQL and Power BI.",
        "Analyst Aug 2018 – Mar 2021",
        "Harbor Freight Partners, Gary, IN",
        "• Modeled 220 routes.",
      ],
      {
        "• Automated the monthly data pull through": "f2 9",
        "SQL and Power BI.": "f2 9",
        "Analyst Aug 2018 – Mar 2021": "f1 10.5",
        "• Modeled 220 routes.": "f2 9",
      },
    );
    const [first, second] = entriesOf(resume, "experience").map(fieldsOf);
    expect(first?.description).toBe(
      "- Automated the monthly data pull through SQL and Power BI.",
    );
    expect(first?.location).toBe("Indianapolis, IN");
    expect(second?.title).toBe("Analyst");
  });

  it("joins a wrapped bullet and keeps a hyphen at the line end", () => {
    const resume = parse([
      ...HEAD,
      "Studio Elbe, Hamburg",
      "• Builds driver-",
      "based forecasts that cut the cycle from 9 days to",
      "4 days through SQL and",
      "Power BI.",
    ]);
    expect(textOf(entriesOf(resume, "experience")[0]?.fields.description)).toBe(
      "- Builds driver-based forecasts that cut the cycle from 9 days to 4 days through SQL and Power BI.",
    );
  });
});
