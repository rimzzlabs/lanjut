import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** The English business sample: Claire Hamilton, a senior financial analyst (FP&A) in Chicago. */
export const PERSONA_BUSINESS_EN: Resume = {
  id: "persona-business-en",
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
      firstName: plain("Claire"),
      lastName: plain("Hamilton"),
      jobTitle: plain("Senior Financial Analyst"),
      email: plain("claire.hamilton@example.com"),
      phone: plain("+13125550148"),
      city: plain("Chicago"),
      province: plain("Illinois"),
      country: plain("United States"),
    },
    links: [
      {
        id: "persona-business-en-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/clairehamilton",
      },
      {
        id: "persona-business-en-link-website",
        platform: "website",
        url: "clairehamilton.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-business-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Financial analyst with "),
                b("9 years"),
                t(
                  " of FP&A and corporate finance experience in consumer goods and logistics. Builds ",
                ),
                i("driver-based forecasts"),
                t(
                  ", budgets, and board reporting that leaders use to decide. Led planning for a ",
                ),
                b("$420M"),
                t(
                  " revenue business and cut the monthly close forecast cycle from 9 days to 4. CFA charterholder, strong in Excel, SQL, and Power BI.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-en-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "persona-business-en-experience-1",
          fields: {
            title: plain("Senior Financial Analyst, FP&A"),
            company: plain("Brightwater Foods"),
            location: plain("Chicago, IL"),
            companyContext: plain(
              "Packaged foods maker with $420M in annual revenue",
            ),
            website: plain("brightwater.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Own the annual budget and "),
                  b("3-year plan"),
                  t(" for the snacks division, with "),
                  b("$420M"),
                  t(" in revenue and 14 cost centers."),
                ),
                li(
                  t(
                    "Rebuilt the rolling forecast as a driver-based model, lifting accuracy from 88% to ",
                  ),
                  b("96%"),
                  t(" within two quarters."),
                ),
                li(
                  t("Found "),
                  b("$6.8M"),
                  t(
                    " in trade-spend savings through promotion ROI analysis, adopted by the sales and marketing leads.",
                  ),
                ),
                li(
                  t("Cut the monthly forecast cycle from 9 days to "),
                  b("4 days"),
                  t(" by automating data pulls in SQL and Power BI."),
                ),
                li(
                  t(
                    "Present quarterly results to the CFO and the board, and mentor two junior analysts.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-en-experience-2",
          fields: {
            title: plain("Financial Analyst"),
            company: plain("Northfield Logistics"),
            location: plain("Indianapolis, IN"),
            companyContext: plain("Regional freight carrier with 1,200 trucks"),
            website: plain("northfield.example.com"),
            startDate: plain("Aug 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("Modeled lane profitability for "),
                  b("220"),
                  t(
                    " freight routes and moved pricing on the 30 weakest, adding ",
                  ),
                  b("$3.1M"),
                  t(" in margin."),
                ),
                li(
                  t("Built the capital plan for a "),
                  b("$45M"),
                  t(
                    " fleet renewal, with lease versus buy scenarios reviewed by the CFO.",
                  ),
                ),
                li(
                  t(
                    "Reduced variance between budget and actual fuel cost from 11% to ",
                  ),
                  b("4%"),
                  t(" with a weekly hedging dashboard."),
                ),
                li(
                  t("Supported the "),
                  link(
                    "fleet electrification study",
                    "https://example.com/northfield-ev-study",
                  ),
                  t(" with a total cost of ownership model."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-en-experience-3",
          fields: {
            title: plain("Staff Accountant"),
            company: plain("Halden Capital Partners"),
            location: plain("Chicago, IL"),
            companyContext: plain(""),
            website: plain("halden.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("Closed the books for "),
                  b("12"),
                  t(
                    " portfolio companies each month and reconciled intercompany balances to zero.",
                  ),
                ),
                li(
                  t("Automated the consolidation workbook, saving "),
                  b("15 hours"),
                  t(" per close."),
                ),
                li(
                  t("Supported two external audits with no material findings."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-en-internship",
      type: "internship",
      title: "Internship",
      entries: [
        {
          id: "persona-business-en-internship-1",
          fields: {
            title: plain("Summer Finance Intern"),
            company: plain("Redstone Bank"),
            location: plain("Milwaukee, WI"),
            companyContext: plain("Regional retail bank"),
            website: plain("redstonebank.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Analyzed "),
                  b("1,500"),
                  t(
                    " small business loan files and flagged 40 with missing covenant data.",
                  ),
                ),
                li(
                  t("Built a "),
                  b("12-month"),
                  t(
                    " deposit forecast that the branch team used for liquidity planning.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-business-en-education-1",
          fields: {
            institution: plain("Midwest Business School"),
            degree: plain("MBA, Corporate Finance (part-time)"),
            location: plain("Chicago, IL"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Graduated with distinction. Coursework in valuation, capital structure, and financial modeling. Finalist in the national case competition.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-en-education-2",
          fields: {
            institution: plain("Lakeshore State University"),
            degree: plain("BBA, Finance"),
            location: plain("Madison, WI"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "GPA 3.7. Dean's List for six semesters. Treasurer of the Investment Club, which managed a ",
                ),
                b("$80K"),
                t(" student fund."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-en-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-business-en-certifications-1",
          fields: {
            name: plain("Chartered Financial Analyst (CFA)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-en-certifications-2",
          fields: {
            name: plain("Financial Modeling & Valuation Analyst (FMVA)"),
            issuer: plain("Corporate Finance Institute"),
            url: plain("corporatefinanceinstitute.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-en-skills-1",
          fields: { name: plain("Financial modeling"), level: plain("Expert") },
        },
        {
          id: "persona-business-en-skills-2",
          fields: {
            name: plain("Budgeting & forecasting"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-en-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-en-skills-4",
          fields: {
            name: plain("Variance analysis"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-business-en-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-en-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-en-skills-7",
          fields: {
            name: plain("SAP & Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-en-skills-8",
          fields: {
            name: plain("Valuation (DCF, comps)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-business-en-languages-2",
          fields: { name: plain("Spanish"), level: plain("Professional") },
        },
        {
          id: "persona-business-en-languages-3",
          fields: { name: plain("German"), level: plain("Basic") },
        },
      ],
    },
  ],
};
