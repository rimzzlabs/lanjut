import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Beispiel-Lebenslauf: Laura Koch, Managerin für digitales Marketing (Zürich, Schweiz). */
export const PERSONA_MARKETING_DE: Resume = {
  id: "persona-marketing-de",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "de",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Laura"),
      lastName: plain("Koch"),
      jobTitle: plain("Managerin Digital Marketing"),
      email: plain("laura.koch@example.com"),
      phone: plain("+41791234567"),
      city: plain("Zürich"),
      province: plain("Zürich"),
      country: plain("Schweiz"),
    },
    links: [
      {
        id: "persona-marketing-de-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/laurakoch",
      },
      {
        id: "persona-marketing-de-link-website",
        platform: "website",
        url: "laurakoch.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-marketing-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Managerin für digitales Marketing mit "),
                b("7 Jahren"),
                t(
                  " Erfahrung in Wachstum, Content und bezahlter Werbung für B2B-SaaS- und E-Commerce-Marken. Hat über ",
                ),
                b("CHF 4,2 Mio."),
                t(" jährliches Werbebudget verantwortet und "),
                i("Full-Funnel-Programme"),
                t(
                  " aufgebaut, die die Akquisitionskosten senken, während die Pipeline wächst. Arbeitet eng mit Vertrieb, Produkt und Design zusammen, um aus Daten Kampagnen zu machen, die pünktlich live gehen.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-marketing-de-experience-1",
          fields: {
            title: plain("Managerin Digital Marketing"),
            company: plain("Klarwelle Software"),
            location: plain("Zürich, Schweiz"),
            companyContext: plain(
              "Workflow-Software für 6’000 mittelgrosse Teams",
            ),
            website: plain("klarwelle.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Verantwortung für ein jährliches Werbebudget von "),
                  b("CHF 2,8 Mio."),
                  t(
                    " über Google Ads, LinkedIn und Meta Ads und Senkung der Kosten pro qualifiziertem Lead um ",
                  ),
                  b("34 %"),
                  t("."),
                ),
                li(
                  t(
                    "Neuaufbau des Lifecycle-E-Mail-Programms in HubSpot, das die Conversion von der Testphase zum Abo in zwei Quartalen von 9 % auf ",
                  ),
                  b("14 %"),
                  t(" steigerte."),
                ),
                li(
                  t(
                    "Leitung eines SEO- und Content-Plans mit 60 Artikeln, der die organischen Anmeldungen in 18 Monaten um ",
                  ),
                  b("120 %"),
                  t(" steigerte."),
                ),
                li(
                  t(
                    "Einführung von Multi-Touch-Attribution in Google Analytics 4 und Looker Studio, die ",
                  ),
                  b("CHF 600’000"),
                  t(" Budget auf die besten Kanäle verlagerte."),
                ),
                li(
                  t(
                    "Führung eines Teams aus vier Marketingfachleuten und zwei Freelancern sowie wöchentliche Growth-Reviews mit der Vertriebsleitung.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-de-experience-2",
          fields: {
            title: plain("Spezialistin Growth Marketing"),
            company: plain("Bergwerk Outdoor"),
            location: plain("Basel, Schweiz"),
            companyContext: plain(
              "Online-Händler für Outdoor-Ausrüstung mit CHF 38 Mio. Umsatz",
            ),
            website: plain("bergwerk.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Steuerung von Suchmaschinenwerbung und Social Ads mit einem kombinierten Return on Ad Spend von ",
                  ),
                  b("4,6x"),
                  t("."),
                ),
                li(
                  t(
                    "Start einer Abbruch-Serie mit 12 E-Mails für verlassene Warenkörbe, die im ersten Jahr ",
                  ),
                  b("CHF 310’000"),
                  t(" Umsatz zurückholte."),
                ),
                li(
                  t("Durchführung von "),
                  b("45"),
                  t(
                    " A/B-Tests auf Landingpages, die die Conversion der Website von 1,8 % auf 2,7 % steigerten.",
                  ),
                ),
                li(
                  t("Wachstum der E-Mail-Liste von 40’000 auf "),
                  b("110’000"),
                  t(" Abonnenten durch Gewinnspiele und ein Treueprogramm."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-de-experience-3",
          fields: {
            title: plain("Marketing-Koordinatorin"),
            company: plain("Limmat Media"),
            location: plain("Zürich, Schweiz"),
            companyContext: plain(""),
            website: plain("limmatmedia.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t("Texten und Planen von Social-Media-Inhalten für "),
                  b("12"),
                  t(
                    " lokale Kunden mit einer durchschnittlichen Interaktionsrate von 5,2 %.",
                  ),
                ),
                li(
                  t(
                    "Erstellung monatlicher Performance-Berichte in Google Analytics, die Kunden für Budgetentscheide nutzten.",
                  ),
                ),
                li(
                  t("Koordination von 20 Events und Webinaren mit insgesamt "),
                  b("3’500"),
                  t(" Anmeldungen."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-de-projects",
      type: "projects",
      title: "Kampagnen",
      entries: [
        {
          id: "persona-marketing-de-projects-1",
          fields: {
            title: plain("Frühlingslancierung Klarwelle"),
            company: plain("Kampagnenleitung"),
            website: plain("klarwelle.example.com/lancierung"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              ul(
                li(
                  t(
                    "Planung einer sechswöchigen Lancierung über Paid, E-Mail und Partnerkanäle mit einem Budget von ",
                  ),
                  b("CHF 450’000"),
                  t("."),
                ),
                li(
                  t("Erzielung von "),
                  b("2’100"),
                  t(" qualifizierten Demos, "),
                  b("28 %"),
                  t(" über dem Ziel, bei Kosten von CHF 214 pro Demo."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-de-projects-2",
          fields: {
            title: plain("Bergsaison-Sale"),
            company: plain("Kanalverantwortung Paid Media"),
            website: plain("bergwerk.example.com/sale"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Steuerung von CHF 180’000 Werbebudget und Erreichen von "),
                  b("CHF 1,4 Mio."),
                  t(" Umsatz in zehn Tagen."),
                ),
                li(
                  t("Veröffentlichung des gesamten Vorgehens als "),
                  link(
                    "öffentliche Fallstudie",
                    "https://laurakoch.example.com/bergsaison-sale",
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
      id: "persona-marketing-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-marketing-de-education-1",
          fields: {
            institution: plain("Universität St. Gallen"),
            degree: plain(
              "Bachelor in Betriebswirtschaft, Schwerpunkt Marketing",
            ),
            location: plain("St. Gallen, Schweiz"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Abschluss "),
                b("magna cum laude"),
                t(
                  ". Kurse in Konsumentenverhalten, Marktforschung und digitaler Analytik. Vizepräsidentin der Marketing-Studierendenvereinigung.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-de-certifications",
      type: "certifications",
      title: "Zertifikate",
      entries: [
        {
          id: "persona-marketing-de-certifications-1",
          fields: {
            name: plain("Google Ads Search Certification"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-de-certifications-2",
          fields: {
            name: plain("HubSpot Inbound Marketing Certification"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-de-certifications-3",
          fields: {
            name: plain("Google-Analytics-Zertifizierung"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/ga4"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-de-skills-1",
          fields: {
            name: plain("Paid Media (Google Ads, Meta Ads, LinkedIn)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-de-skills-2",
          fields: {
            name: plain("SEO und Content-Strategie"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-de-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-de-skills-4",
          fields: {
            name: plain("HubSpot und E-Mail-Marketing"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-de-skills-5",
          fields: {
            name: plain("A/B-Tests und Conversion-Optimierung"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-de-skills-6",
          fields: {
            name: plain("Budgetplanung und Prognosen"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-de-skills-7",
          fields: {
            name: plain("Attributionsmodelle"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-de-skills-8",
          fields: {
            name: plain("Looker-Studio-Dashboards"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-de-skills-9",
          fields: {
            name: plain("Teamführung"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-de-skills-10",
          fields: {
            name: plain("Werbetexte"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-marketing-de-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "persona-marketing-de-languages-3",
          fields: { name: plain("Französisch"), level: plain("Basic") },
        },
      ],
    },
  ],
};
