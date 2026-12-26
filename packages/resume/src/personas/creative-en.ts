import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** English creative sample: Maya Brennan, Senior Brand Designer in Chicago. */
export const PERSONA_CREATIVE_EN: Resume = {
  id: "persona-creative-en",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "en",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Maya"),
      lastName: plain("Brennan"),
      jobTitle: plain("Senior Brand Designer"),
      email: plain("maya.brennan@example.com"),
      phone: plain("+13125550142"),
      city: plain("Chicago"),
      province: plain("Illinois"),
      country: plain("United States"),
    },
    links: [
      {
        id: "persona-creative-en-link-behance",
        platform: "behance",
        url: "behance.net/mayabrennan",
      },
      {
        id: "persona-creative-en-link-website",
        platform: "website",
        url: "mayabrennan.example.com",
      },
      {
        id: "persona-creative-en-link-instagram",
        platform: "instagram",
        url: "instagram.com/mayabrennan.studio",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-creative-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Brand designer with "),
                b("9 years"),
                t(
                  " of experience building identities, editorial systems, and launch campaigns for consumer and cultural clients. Known for turning a vague brief into a ",
                ),
                i("clear visual voice"),
                t(
                  " that teams can apply without a designer in the room. Strong in typography, art direction, and workshop-led strategy.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-en-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "persona-creative-en-experience-1",
          fields: {
            title: plain("Senior Brand Designer"),
            company: plain("Lakeshore Creative"),
            location: plain("Chicago, IL"),
            companyContext: plain(
              "Independent branding studio with 24 designers and strategists",
            ),
            website: plain("lakeshorecreative.example.com"),
            startDate: plain("Feb 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Lead identity projects from discovery to guidelines for "),
                  b("12 clients"),
                  t(" a year, from food startups to regional museums."),
                ),
                li(
                  t(
                    "Rebuilt the studio's brand guideline template, cutting handoff time by ",
                  ),
                  b("35%"),
                  t(" and reducing client revision rounds from four to two."),
                ),
                li(
                  t(
                    "Art directed a seasonal campaign for a beverage client that reached ",
                  ),
                  b("2.4M"),
                  t(" people and lifted shelf sales by "),
                  b("18%"),
                  t("."),
                ),
                li(
                  t(
                    "Run two-day naming and positioning workshops with founders, and write the strategy deck that follows.",
                  ),
                ),
                li(
                  t(
                    "Mentor three junior designers and review all type and color decisions before client presentations.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-en-experience-2",
          fields: {
            title: plain("Brand Designer"),
            company: plain("Fieldnote Agency"),
            location: plain("Minneapolis, MN"),
            companyContext: plain(""),
            website: plain("fieldnote.example.com"),
            startDate: plain("Jun 2018"),
            endDate: plain("Jan 2021"),
            description: prose(
              ul(
                li(
                  t("Designed visual systems for "),
                  b("20+"),
                  t(
                    " retail and hospitality brands, including logos, packaging, and signage.",
                  ),
                ),
                li(
                  t(
                    "Created a modular packaging system for a tea brand that cut print costs by ",
                  ),
                  b("22%"),
                  t(" across "),
                  b("14 SKUs"),
                  t("."),
                ),
                li(
                  t(
                    "Partnered with copywriters on tone of voice documents used by sales and support teams.",
                  ),
                ),
                li(
                  t("Presented concepts to clients weekly and won "),
                  b("7 of 9"),
                  t(" pitches in my final year."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-en-experience-3",
          fields: {
            title: plain("Junior Graphic Designer"),
            company: plain("Plainview Press"),
            location: plain("Madison, WI"),
            companyContext: plain(""),
            website: plain("plainviewpress.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("May 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Laid out books, posters, and a quarterly magazine in InDesign for an independent publisher.",
                  ),
                ),
                li(
                  t("Prepared print-ready files and proofed "),
                  b("60+"),
                  t(" titles with no reprint errors."),
                ),
                li(
                  t(
                    "Redesigned the magazine grid, which raised subscriptions by ",
                  ),
                  b("12%"),
                  t(" in its first year."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-creative-en-education-1",
          fields: {
            institution: plain("Midwest School of Art and Design"),
            degree: plain("B.F.A. Graphic Design"),
            location: plain("Chicago, IL"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Graduated with honors. Thesis on "),
                i("wayfinding for small museums"),
                t(". Teaching assistant for the typography studio."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-en-education-2",
          fields: {
            institution: plain("Type Directors Workshop"),
            degree: plain("Advanced Typography Certificate"),
            location: plain("Chicago, IL"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "A part-time course in type design, lettering, and variable fonts.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-en-projects",
      type: "projects",
      title: "Selected Work",
      entries: [
        {
          id: "persona-creative-en-projects-1",
          fields: {
            title: plain("Harbor Coffee Rebrand"),
            company: plain("Lead designer"),
            website: plain("mayabrennan.example.com/harbor"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Rebuilt the identity, packaging, and "),
                  b("6"),
                  t(" store interiors for a regional roaster."),
                ),
                li(
                  t("Foot traffic grew "),
                  b("27%"),
                  t(" in the quarter after launch."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-en-projects-2",
          fields: {
            title: plain("Open Studios Poster Series"),
            company: plain("Art director"),
            website: plain("mayabrennan.example.com/open-studios"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t("Directed an annual poster series for a "),
                  b("40-studio"),
                  t(" arts collective, printed in two inks."),
                ),
                li(
                  t("Full series online at "),
                  link(
                    "mayabrennan.example.com",
                    "https://mayabrennan.example.com/open-studios",
                  ),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-en-awards",
      type: "custom",
      variant: "list",
      title: "Awards",
      entries: [
        {
          id: "persona-creative-en-awards-1",
          fields: {
            title: plain("Gold Award, Packaging Design"),
            subtitle: plain("Midwest Design Awards"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("For the Harbor Coffee system, chosen from "),
                b("310"),
                t(" entries."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-en-awards-2",
          fields: {
            title: plain("Emerging Designer of the Year"),
            subtitle: plain("Chicago Creative Guild"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(
              p(t("Named for the Fieldnote tea packaging line.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-en-skills-1",
          fields: { name: plain("Brand identity"), level: plain("Expert") },
        },
        {
          id: "persona-creative-en-skills-2",
          fields: { name: plain("Typography"), level: plain("Expert") },
        },
        {
          id: "persona-creative-en-skills-3",
          fields: { name: plain("Art direction"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-en-skills-4",
          fields: { name: plain("Packaging design"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-en-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-en-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-en-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-en-skills-8",
          fields: {
            name: plain("Motion basics (After Effects)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-en-skills-9",
          fields: {
            name: plain("Workshop facilitation"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-en-skills-10",
          fields: {
            name: plain("Copy collaboration"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-creative-en-languages-2",
          fields: { name: plain("Spanish"), level: plain("Professional") },
        },
        {
          id: "persona-creative-en-languages-3",
          fields: { name: plain("German"), level: plain("Basic") },
        },
      ],
    },
  ],
};
