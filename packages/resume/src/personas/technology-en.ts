import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** English persona: Marcus Reyes, Data Scientist (Austin, TX). */
export const PERSONA_TECHNOLOGY_EN: Resume = {
  id: "persona-technology-en",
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
      firstName: plain("Marcus"),
      lastName: plain("Reyes"),
      jobTitle: plain("Data Scientist"),
      email: plain("marcus.reyes@example.com"),
      phone: plain("+1 512 555 0148"),
      city: plain("Austin"),
      province: plain("TX"),
      country: plain("United States"),
    },
    links: [
      {
        id: "persona-technology-en-link-github",
        platform: "github",
        url: "github.com/mwhitfield",
      },
      {
        id: "persona-technology-en-link-kaggle",
        platform: "kaggle",
        url: "kaggle.com/mwhitfield",
      },
      {
        id: "persona-technology-en-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/marcusreyes",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-technology-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Data scientist with "),
                b("7+ years"),
                t(
                  " turning messy product and transaction data into models that ship. Strong in ",
                ),
                b("Python"),
                t(", "),
                b("SQL"),
                t(", and "),
                i("causal inference"),
                t(
                  ", with a record of forecasting and ranking systems that moved revenue and retention. Comfortable owning a project from the first query to the production monitor.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-en-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "persona-technology-en-experience-1",
          fields: {
            title: plain("Senior Data Scientist"),
            company: plain("Northwind Analytics"),
            location: plain("Austin, TX"),
            companyContext: plain(
              "Retail analytics platform serving 600 stores",
            ),
            website: plain("northwind.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Built a demand forecasting model on gradient boosted trees that cut stockout rates by ",
                  ),
                  b("18%"),
                  t(" across "),
                  b("600"),
                  t(" stores."),
                ),
                li(
                  t(
                    "Designed an experimentation framework with CUPED variance reduction, shortening average test length from 21 days to ",
                  ),
                  b("12 days"),
                  t("."),
                ),
                li(
                  t(
                    "Moved a nightly batch scoring job to a streaming pipeline, dropping prediction latency from 6 hours to ",
                  ),
                  b("4 minutes"),
                  t("."),
                ),
                li(
                  t("Published the open source "),
                  link(
                    "northwind-forecast",
                    "https://github.com/mwhitfield/northwind-forecast",
                  ),
                  t(" toolkit, adopted by "),
                  b("5"),
                  t(" internal teams."),
                ),
                li(
                  t("Mentored "),
                  b("3"),
                  t(
                    " analysts and set the team's review checklist for features, leakage, and model cards.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-en-experience-2",
          fields: {
            title: plain("Data Scientist"),
            company: plain("Lumen Retail Group"),
            location: plain("Dallas, TX"),
            companyContext: plain(""),
            website: plain("lumenretail.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Trained a churn model on "),
                  b("2.4M"),
                  t(" loyalty accounts, lifting campaign response by "),
                  b("22%"),
                  t(" and saving "),
                  b("$1.1M"),
                  t(" a year in offers."),
                ),
                li(
                  t(
                    "Created a product ranking model for the web store that raised add-to-cart rate by ",
                  ),
                  b("9%"),
                  t(" in an A/B test."),
                ),
                li(
                  t(
                    "Automated weekly executive reporting in dbt and SQL, saving analysts about ",
                  ),
                  b("10 hours"),
                  t(" a week."),
                ),
                li(
                  t("Wrote the "),
                  i("data quality"),
                  t(" checks that caught "),
                  b("14"),
                  t(" upstream schema breaks before they reached dashboards."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-en-experience-3",
          fields: {
            title: plain("Data Analyst"),
            company: plain("Bluepeak Health"),
            location: plain("Houston, TX"),
            companyContext: plain(""),
            website: plain("bluepeak.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t(
                    "Modeled patient no-show risk with logistic regression, helping clinics cut missed visits by ",
                  ),
                  b("11%"),
                  t("."),
                ),
                li(
                  t("Built Tableau dashboards for "),
                  b("40"),
                  t(" clinic managers and retired "),
                  b("30"),
                  t(" manual spreadsheets."),
                ),
                li(
                  t(
                    "Cleaned and linked claims data from three systems, reaching a ",
                  ),
                  b("97%"),
                  t(" match rate."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-en-projects",
      type: "projects",
      title: "Projects",
      entries: [
        {
          id: "persona-technology-en-projects-1",
          fields: {
            title: plain("northwind-forecast"),
            company: plain("Creator and maintainer"),
            website: plain("github.com/mwhitfield/northwind-forecast"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Open source toolkit for hierarchical time series forecasting with ",
                  ),
                  b("900+"),
                  t(" GitHub stars."),
                ),
                li(
                  t(
                    "Includes backtesting, prediction intervals, and a small CLI for scheduled runs.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-en-projects-2",
          fields: {
            title: plain("Kaggle Tabular Playground"),
            company: plain("Gold medal, top 1%"),
            website: plain("kaggle.com/mwhitfield"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Placed "),
                  b("12th of 1,900"),
                  t(
                    " teams with a stacked ensemble and careful cross validation.",
                  ),
                ),
                li(
                  t("Shared a notebook on feature selection that gathered "),
                  b("3,000+"),
                  t(" upvotes."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-technology-en-education-1",
          fields: {
            institution: plain("Lakeview State University"),
            degree: plain("M.S. Statistics"),
            location: plain("Austin, TX"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "GPA 3.9. Thesis on Bayesian hierarchical models for sparse sales data. Teaching assistant for applied regression.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-en-education-2",
          fields: {
            institution: plain("Lakeview State University"),
            degree: plain("B.S. Mathematics"),
            location: plain("Austin, TX"),
            startDate: plain("2011"),
            endDate: plain("2015"),
            details: prose(
              p(t("Minor in computer science. Graduated with honors.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-en-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-technology-en-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("TensorFlow Certification Program"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-en-certifications-2",
          fields: {
            name: plain("Professional Data Engineer"),
            issuer: plain("Cloud Skills Institute"),
            url: plain("cloudskills.example.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-technology-en-publications",
      type: "custom",
      variant: "list",
      title: "Publications and Talks",
      entries: [
        {
          id: "persona-technology-en-publications-1",
          fields: {
            title: plain("Variance Reduction for Retail A/B Tests"),
            subtitle: plain("Applied Statistics Conference"),
            startDate: plain("Oct 2023"),
            endDate: plain("Oct 2023"),
            description: prose(
              p(
                t("Talk on "),
                b("CUPED"),
                t(" in practice, with a worked example from "),
                b("600"),
                t(" stores."),
              ),
            ),
          },
        },
        {
          id: "persona-technology-en-publications-2",
          fields: {
            title: plain("Forecasting Hierarchies at Scale"),
            subtitle: plain("Data Science Meetup Austin"),
            startDate: plain("Mar 2022"),
            endDate: plain("Mar 2022"),
            description: prose(
              p(
                t("Invited talk to a room of "),
                b("250"),
                t(
                  " attendees on reconciling forecasts across store and region.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-en-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-en-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-en-skills-3",
          fields: {
            name: plain("Experiment design and causal inference"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-en-skills-4",
          fields: {
            name: plain("Time series forecasting"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-en-skills-5",
          fields: {
            name: plain("XGBoost and LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-en-skills-6",
          fields: { name: plain("dbt and Airflow"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-en-skills-7",
          fields: {
            name: plain("Tableau and Looker"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-en-skills-8",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-en-skills-9",
          fields: {
            name: plain("MLflow and model monitoring"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-technology-en-skills-10",
          fields: { name: plain("R"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-technology-en-languages-2",
          fields: { name: plain("Spanish"), level: plain("Professional") },
        },
        {
          id: "persona-technology-en-languages-3",
          fields: { name: plain("German"), level: plain("Basic") },
        },
      ],
    },
  ],
};
