import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Dr. Grace Whitfield, postdoctoral researcher in environmental science (US). */
export const PERSONA_ACADEMIC_EN: Resume = {
  id: "persona-academic-en",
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
      firstName: plain("Grace"),
      lastName: plain("Whitfield"),
      jobTitle: plain("Postdoctoral Researcher, Environmental Science"),
      email: plain("grace.whitfield@example.com"),
      phone: plain("+15035550142"),
      city: plain("Portland"),
      province: plain("Oregon"),
      country: plain("United States"),
    },
    links: [
      {
        id: "persona-academic-en-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=mwhitfield",
      },
      {
        id: "persona-academic-en-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0002-4417-0583",
      },
      {
        id: "persona-academic-en-link-website",
        platform: "website",
        url: "gracewhitfield.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-academic-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Environmental scientist with "),
                b("6 years"),
                t(" of research on "),
                b("watershed nitrogen cycling"),
                t(
                  " and the effects of wildfire on stream water quality. Author of ",
                ),
                b("11 peer-reviewed papers"),
                t(", with a focus on "),
                i("field sampling at scale"),
                t(
                  " and reproducible data pipelines in R and Python. Experienced in leading small field crews, securing funding, and mentoring graduate students.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "persona-academic-en-experience-1",
          fields: {
            title: plain("Postdoctoral Research Associate"),
            company: plain("Cascadia Water Research Institute"),
            location: plain("Portland, OR"),
            companyContext: plain(
              "Independent institute studying Pacific Northwest river basins",
            ),
            website: plain("cwri.example.com"),
            startDate: plain("Sep 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Lead a "),
                  b("3-year"),
                  t(" study of post-wildfire nitrate export across "),
                  b("24 headwater catchments"),
                  t(", with a team of 2 technicians and 4 students."),
                ),
                li(
                  t("Built a sensor network of "),
                  b("60 loggers"),
                  t(
                    " that records stream chemistry every 15 minutes and cut manual sampling trips by ",
                  ),
                  b("45%"),
                  t("."),
                ),
                li(
                  t("Wrote an open "),
                  link(
                    "R package for stream data cleaning",
                    "https://github.com/mwhitfield/streamtidy",
                  ),
                  t(", now used by "),
                  b("9 research groups"),
                  t("."),
                ),
                li(
                  t("Raised "),
                  b("$310,000"),
                  t(
                    " in follow-on funding as co-investigator on two grant proposals.",
                  ),
                ),
                li(
                  t("Supervise "),
                  b("5 graduate students"),
                  t(
                    " and teach a yearly field methods workshop for 18 participants.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-experience-2",
          fields: {
            title: plain("Graduate Research Assistant"),
            company: plain(
              "Northfield University, Department of Earth and Environmental Sciences",
            ),
            location: plain("Northfield, MN"),
            companyContext: plain(""),
            website: plain("northfield.example.edu"),
            startDate: plain("Aug 2017"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t("Studied nitrogen retention in restored wetlands across "),
                  b("12 sites"),
                  t(" over "),
                  b("4 growing seasons"),
                  t("."),
                ),
                li(
                  t("Analyzed "),
                  b("8,000+ water samples"),
                  t(
                    " with ion chromatography and cut the data processing time from 3 days to ",
                  ),
                  b("6 hours"),
                  t(" with a scripted pipeline."),
                ),
                li(
                  t("Presented results at "),
                  b("7 national conferences"),
                  t(" and won the best student talk award in 2021."),
                ),
                li(
                  t("Trained "),
                  b("10 undergraduate"),
                  t(" field assistants in sampling and lab safety."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-experience-3",
          fields: {
            title: plain("Research Technician"),
            company: plain("Lakeshore Ecology Laboratory"),
            location: plain("Duluth, MN"),
            companyContext: plain(""),
            website: plain("lakeshore-lab.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Jul 2017"),
            description: prose(
              ul(
                li(
                  t("Ran monthly water quality surveys on "),
                  b("15 lakes"),
                  t(" and kept a "),
                  b("10-year"),
                  t(" monitoring database up to date."),
                ),
                li(
                  t("Cut sample labeling errors by "),
                  b("60%"),
                  t(" by introducing barcoded bottles and a shared log."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-academic-en-education-1",
          fields: {
            institution: plain("Northfield University"),
            degree: plain("Ph.D. Environmental Science"),
            location: plain("Northfield, MN"),
            startDate: plain("2017"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("Dissertation: "),
                i(
                  "Nitrogen retention in restored wetlands under changing rainfall",
                ),
                t(
                  ". Advisor: Prof. Daniel Okafor. Funded by a national graduate research fellowship.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-education-2",
          fields: {
            institution: plain("Lakeview State University"),
            degree: plain("M.Sc. Ecology"),
            location: plain("Duluth, MN"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Thesis on phosphorus loading in small lakes. Graduated with distinction.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-education-3",
          fields: {
            institution: plain("Lakeview State University"),
            degree: plain("B.Sc. Environmental Biology"),
            location: plain("Duluth, MN"),
            startDate: plain("2009"),
            endDate: plain("2013"),
            details: prose(
              p(
                t(
                  "Graduated with honors (GPA 3.9). Undergraduate research in the aquatic ecology lab.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-publications",
      type: "custom",
      title: "Publications",
      variant: "list",
      entries: [
        {
          id: "persona-academic-en-publications-1",
          fields: {
            title: plain(
              "Wildfire effects on nitrate export from forested headwater streams",
            ),
            subtitle: plain("Journal of Hydrology and Biogeochemistry"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("First author. Cited "), b("38 times"), t(".")),
            ),
          },
        },
        {
          id: "persona-academic-en-publications-2",
          fields: {
            title: plain(
              "Sensor networks for continuous stream chemistry: lessons from three field seasons",
            ),
            subtitle: plain("Environmental Monitoring and Methods"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Co-authored with 6 collaborators. See the "),
                link("open dataset", "https://example.com/data/streams"),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-publications-3",
          fields: {
            title: plain(
              "Nitrogen retention in restored wetlands under variable rainfall",
            ),
            subtitle: plain("Ecological Restoration Letters"),
            startDate: plain("2022"),
            endDate: plain("2022"),
            description: prose(
              p(t("First author. Based on the doctoral dissertation.")),
            ),
          },
        },
        {
          id: "persona-academic-en-publications-4",
          fields: {
            title: plain("Phosphorus loading in small glacial lakes"),
            subtitle: plain("Freshwater Science Review"),
            startDate: plain("2016"),
            endDate: plain("2016"),
            description: prose(
              p(t("Second author, from the master's thesis.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-grants",
      type: "custom",
      title: "Grants and awards",
      variant: "list",
      entries: [
        {
          id: "persona-academic-en-grants-1",
          fields: {
            title: plain("Early Career Research Grant"),
            subtitle: plain("National Environmental Science Foundation"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(
                b("$180,000"),
                t(" over 3 years for the post-wildfire water quality study."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-grants-2",
          fields: {
            title: plain("Best Student Talk"),
            subtitle: plain(
              "Annual Meeting of the Society for Aquatic Sciences",
            ),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(t("Chosen from "), b("140"), t(" student presentations.")),
            ),
          },
        },
        {
          id: "persona-academic-en-grants-3",
          fields: {
            title: plain("Graduate Research Fellowship"),
            subtitle: plain("National Science Council"),
            startDate: plain("2018"),
            endDate: plain("2018"),
            description: prose(
              p(t("Three years of full funding for doctoral research.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-organizations",
      type: "organizations",
      title: "Teaching and service",
      entries: [
        {
          id: "persona-academic-en-organizations-1",
          fields: {
            role: plain("Peer Reviewer"),
            organization: plain("Journal of Hydrology and Biogeochemistry"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Reviewed "),
                  b("14 manuscripts"),
                  t(" on stream chemistry and watershed modeling."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-en-organizations-2",
          fields: {
            role: plain("Teaching Assistant"),
            organization: plain(
              "Northfield University, Introduction to Environmental Data Analysis",
            ),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Taught R labs for "),
                  b("60 students"),
                  t(" a year and rewrote the course exercises."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-en-skills-1",
          fields: { name: plain("R and tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-en-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-en-skills-3",
          fields: {
            name: plain("Statistical modeling"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-en-skills-4",
          fields: {
            name: plain("Hydrochemistry and lab analysis"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-en-skills-5",
          fields: {
            name: plain("GIS (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-en-skills-6",
          fields: {
            name: plain("Sensor networks and field instrumentation"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-en-skills-7",
          fields: { name: plain("Grant writing"), level: plain("Advanced") },
        },
        {
          id: "persona-academic-en-skills-8",
          fields: { name: plain("Scientific writing"), level: plain("Expert") },
        },
        {
          id: "persona-academic-en-skills-9",
          fields: {
            name: plain("Reproducible research (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-en-skills-10",
          fields: {
            name: plain("Student mentoring"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-academic-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-academic-en-languages-2",
          fields: { name: plain("Spanish"), level: plain("Professional") },
        },
        {
          id: "persona-academic-en-languages-3",
          fields: { name: plain("German"), level: plain("Basic") },
        },
      ],
    },
  ],
};
