import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Sample résumé: Olivia Carter, Digital Marketing Manager (US). */
export const PERSONA_MARKETING_EN: Resume = {
  id: "persona-marketing-en",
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
      firstName: plain("Olivia"),
      lastName: plain("Carter"),
      jobTitle: plain("Digital Marketing Manager"),
      email: plain("olivia.carter@example.com"),
      phone: plain("+15125550142"),
      city: plain("Austin"),
      province: plain("Texas"),
      country: plain("United States"),
    },
    links: [
      {
        id: "persona-marketing-en-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/oliviacarter",
      },
      {
        id: "persona-marketing-en-link-website",
        platform: "website",
        url: "oliviacarter.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-marketing-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Digital marketing manager with "),
                b("7 years"),
                t(
                  " of experience in growth, content, and paid media for B2B SaaS and e-commerce brands. Has managed over ",
                ),
                b("$4.2M"),
                t(" in annual ad spend and built "),
                i("full-funnel programs"),
                t(
                  " that lower acquisition cost while pipeline grows. Works closely with sales, product, and design to turn data into campaigns that ship on time.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-en-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "persona-marketing-en-experience-1",
          fields: {
            title: plain("Digital Marketing Manager"),
            company: plain("Brightwave Software"),
            location: plain("Austin, TX"),
            companyContext: plain("Workflow software for 6,000 mid-size teams"),
            website: plain("brightwave.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Own a "),
                  b("$2.8M"),
                  t(
                    " yearly paid budget across Google Ads, LinkedIn, and Meta Ads, and cut cost per qualified lead by ",
                  ),
                  b("34%"),
                  t("."),
                ),
                li(
                  t(
                    "Rebuilt the lifecycle email program in HubSpot, lifting trial-to-paid conversion from 9% to ",
                  ),
                  b("14%"),
                  t(" in two quarters."),
                ),
                li(
                  t(
                    "Led an SEO and content plan of 60 articles that grew organic sign-ups by ",
                  ),
                  b("120%"),
                  t(" in 18 months."),
                ),
                li(
                  t(
                    "Set up multi-touch attribution in Google Analytics 4 and Looker Studio, which moved ",
                  ),
                  b("$600K"),
                  t(" of spend to the best channels."),
                ),
                li(
                  t(
                    "Manage a team of four marketers and two freelancers, and run a weekly growth review with sales leaders.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-en-experience-2",
          fields: {
            title: plain("Growth Marketing Specialist"),
            company: plain("Lone Star Outfitters"),
            location: plain("Dallas, TX"),
            companyContext: plain(
              "Online outdoor gear retailer with $38M in sales",
            ),
            website: plain("lonestaroutfitters.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Ran paid search and paid social with a blended return on ad spend of ",
                  ),
                  b("4.6x"),
                  t("."),
                ),
                li(
                  t("Launched a 12-email abandoned cart flow that recovered "),
                  b("$310K"),
                  t(" in revenue in the first year."),
                ),
                li(
                  t("Ran "),
                  b("45"),
                  t(
                    " A/B tests on landing pages, which raised site conversion from 1.8% to 2.7%.",
                  ),
                ),
                li(
                  t("Grew the email list from 40,000 to "),
                  b("110,000"),
                  t(" subscribers through giveaways and a loyalty sign-up."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-en-experience-3",
          fields: {
            title: plain("Marketing Coordinator"),
            company: plain("Pecan Street Media"),
            location: plain("Austin, TX"),
            companyContext: plain(""),
            website: plain("pecanstreetmedia.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t("Wrote and scheduled social content for "),
                  b("12"),
                  t(" local clients, with an average engagement rate of 5.2%."),
                ),
                li(
                  t(
                    "Built monthly performance reports in Google Analytics that clients used for budget decisions.",
                  ),
                ),
                li(
                  t("Coordinated 20 events and webinars with a total of "),
                  b("3,500"),
                  t(" registrations."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-en-projects",
      type: "projects",
      title: "Campaigns",
      entries: [
        {
          id: "persona-marketing-en-projects-1",
          fields: {
            title: plain("Brightwave Spring Launch"),
            company: plain("Campaign lead"),
            website: plain("brightwave.example.com/launch"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              ul(
                li(
                  t(
                    "Planned a six-week launch across paid, email, and partner channels with a ",
                  ),
                  b("$450K"),
                  t(" budget."),
                ),
                li(
                  t("Delivered "),
                  b("2,100"),
                  t(" qualified demos, "),
                  b("28%"),
                  t(" above target, at a cost per demo of $214."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-en-projects-2",
          fields: {
            title: plain("Trail Season Sale"),
            company: plain("Channel owner, paid media"),
            website: plain("lonestaroutfitters.example.com/sale"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Managed a $180K paid budget and reached "),
                  b("$1.4M"),
                  t(" in sales over ten days."),
                ),
                li(
                  t("Shared the full playbook as a "),
                  link(
                    "public case study",
                    "https://oliviacarter.example.com/trail-season-sale",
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
      id: "persona-marketing-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-marketing-en-education-1",
          fields: {
            institution: plain("University of Texas at Austin"),
            degree: plain("Bachelor of Business Administration in Marketing"),
            location: plain("Austin, TX"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Graduated "),
                b("magna cum laude"),
                t(
                  ". Coursework in consumer behavior, market research, and digital analytics. Vice president of the American Marketing Association student chapter.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-en-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-marketing-en-certifications-1",
          fields: {
            name: plain("Google Ads Search Certification"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-en-certifications-2",
          fields: {
            name: plain("HubSpot Inbound Marketing Certification"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-en-certifications-3",
          fields: {
            name: plain("Google Analytics Certification"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/ga4"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-en-skills-1",
          fields: {
            name: plain("Paid media (Google Ads, Meta Ads, LinkedIn)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-en-skills-2",
          fields: {
            name: plain("SEO and content strategy"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-en-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-en-skills-4",
          fields: {
            name: plain("HubSpot and email marketing"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-en-skills-5",
          fields: {
            name: plain("A/B testing and CRO"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-en-skills-6",
          fields: {
            name: plain("Budget planning and forecasting"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-en-skills-7",
          fields: {
            name: plain("Attribution modeling"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-en-skills-8",
          fields: {
            name: plain("Looker Studio dashboards"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-en-skills-9",
          fields: { name: plain("Team leadership"), level: plain("Advanced") },
        },
        {
          id: "persona-marketing-en-skills-10",
          fields: { name: plain("Copywriting"), level: plain("Advanced") },
        },
      ],
    },
    {
      id: "persona-marketing-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-marketing-en-languages-2",
          fields: { name: plain("Spanish"), level: plain("Professional") },
        },
        {
          id: "persona-marketing-en-languages-3",
          fields: { name: plain("Portuguese"), level: plain("Basic") },
        },
      ],
    },
  ],
};
