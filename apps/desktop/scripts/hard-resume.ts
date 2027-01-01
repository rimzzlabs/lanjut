import {
  b,
  i,
  li,
  link,
  p,
  plain,
  prose,
  t,
  ul,
} from "../../../packages/resume/src/seed-runs";
import type { Resume } from "../../../packages/resume/src/types";
import EXAMPLES from "../../../packages/resume/tests/fixtures/nested-examples.json";

/** A 2x3 PNG. */
const PHOTO =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAIAAAADCAIAAAA2iEnWAAAAGElEQVR42mNgiDoBQnJRJ4CIwSbqBBABAEeRB4HFfUVAAAAAAElFTkSuQmCC";

const bothMarks = {
  type: "text",
  text: "bold italic link",
  marks: [
    { type: "bold" },
    { type: "italic" },
    { type: "link", attrs: { href: "https://example.com/a(b)c" } },
  ],
};

/** A résumé that sets every option and holds the text that is hard to keep. */
export const HARD_RESUME: Resume = {
  id: "hard",
  schemaVersion: 28,
  title: 'Hard "case" \\ résumé',
  templateId: "elok",
  language: "fr",
  showIcons: false,
  photoSize: 72,
  photoRadius: 50,
  photoAlign: "center",
  sectionSpacing: -4,
  font: "eb-garamond",
  letterSpacing: 0.25,
  lineHeight: 1.55,
  nameScale: 1.1,
  titleScale: 0.9,
  bodyScale: 1.05,
  colors: { name: "#1e3a8a", heading: "#0f766e", rule: "#b91c1c" },
  contactLabels: { email: "Write to me", "link-b": "Portfolio", gone: "Old" },
  profileId: "profile-one",
  revision: 7,
  createdAt: "2026-01-02T03:04:05.678Z",
  updatedAt: "2026-02-03T04:05:06.789Z",
  header: {
    photo: PHOTO,
    fields: {
      firstName: plain("Zoë"),
      lastName: plain("O'Neill-Núñez"),
      jobTitle: plain("R&D <Lead>"),
      email: plain("zoe@example.com"),
      phone: plain("+33 6 12 34 56 78"),
      city: plain("Paris"),
      province: plain(""),
      country: plain("France"),
    },
    links: [
      { id: "link-a", platform: "orcid", url: "orcid.org/0000-0001" },
      { id: "link-b", platform: "website", url: "https://zoe.example.com" },
      { id: "link-c", platform: "other", url: "  " },
    ],
  },
  sections: [
    {
      id: "s-summary",
      type: "summary",
      title: "À propos",
      entries: [
        {
          id: "s-summary-1",
          fields: {
            body: prose(
              p(
                t("Text with * stars, [brackets], a \\ slash and "),
                b("bold "),
                i(" italic"),
                bothMarks,
              ),
              p(),
              p(t("- not a list")),
              p(t("1. not a list either")),
              p(link("unsafe", "javascript:alert(1)"), t(" stays text")),
            ),
          },
        },
      ],
    },
    {
      id: "s-custom-list",
      type: "custom",
      title: "Awards",
      variant: "list",
      entries: [
        {
          id: "award-1",
          fields: {
            title: plain("Best paper"),
            subtitle: plain("ICML"),
            startDate: plain("Aug 2024"),
            endDate: plain(""),
            description: prose({
              type: "orderedList",
              content: [li(t("First")), li(b("Second"), t(" item"))],
            }),
          },
        },
      ],
    },
    {
      id: "s-skills",
      type: "skills",
      title: "Skills",
      columns: 1,
      showProficiency: false,
      entries: [
        {
          id: "skill-1",
          fields: { name: plain("Rust"), level: plain("Expert") },
        },
        { id: "skill-2", fields: { name: plain(""), level: plain("") } },
      ],
    },
    {
      id: "s-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "job-old",
          fields: {
            title: plain("Old job"),
            company: plain("First"),
            location: plain(""),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Feb 2010"),
            endDate: plain("2012"),
            description: prose(p()),
          },
        },
        {
          id: "job-new",
          fields: {
            title: plain("New job"),
            company: plain(""),
            location: plain("Lyon"),
            companyContext: plain("A company"),
            website: plain("http://new.example.com"),
            startDate: plain("Aug 2020"),
            endDate: plain("Present"),
            description: prose(ul(li(t("Did ")), li()), p(t("After"))),
          },
        },
      ],
    },
    {
      id: "s-custom-rich",
      type: "custom",
      title: "Hobbies",
      variant: "rich",
      entries: [
        {
          id: "hobby",
          fields: {
            body: prose(
              p(t("Climbing 🧗 and 山登り")),
              ...EXAMPLES.flatMap((example) => example.document.content),
            ),
          },
        },
      ],
    },
    {
      id: "s-languages",
      type: "languages",
      title: "Languages",
      entries: [
        {
          id: "lang-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
      ],
    },
    {
      id: "s-education",
      type: "education",
      title: "Education",
      hidden: true,
      entries: [
        {
          id: "edu-1",
          fields: {
            institution: plain("Sorbonne"),
            degree: plain("PhD"),
            location: plain("Paris"),
            startDate: plain("2014"),
            endDate: plain("2018"),
            details: prose(p(t("Hidden"))),
          },
        },
      ],
    },
    { id: "s-projects", type: "projects", title: "Projects", entries: [] },
    {
      id: "s-organizations",
      type: "organizations",
      title: "Organizations",
      entries: [],
    },
    {
      id: "s-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "cert-1",
          fields: { name: plain("Cert"), issuer: plain(""), url: plain("") },
        },
      ],
    },
    { id: "s-internship", type: "internship", title: "Stage", entries: [] },
  ],
};
