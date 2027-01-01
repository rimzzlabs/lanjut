import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona auf Deutsch: Sarah Becker, Senior Finanzanalystin (FP&A) in Frankfurt am Main. */
export const PERSONA_BUSINESS_DE: Resume = {
  id: "persona-business-de",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "de",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Sarah"),
      lastName: plain("Becker"),
      jobTitle: plain("Senior Finanzanalystin"),
      email: plain("sarah.becker@example.com"),
      phone: plain("+4917012345148"),
      city: plain("Frankfurt am Main"),
      province: plain("Hessen"),
      country: plain("Deutschland"),
    },
    links: [
      {
        id: "persona-business-de-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/sarahbecker",
      },
      {
        id: "persona-business-de-link-website",
        platform: "website",
        url: "sarahbecker.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-business-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Finanzanalystin mit "),
                b("9 Jahren"),
                t(
                  " Erfahrung in FP&A und Corporate Finance in Konsumgütern und Logistik. Erstellt ",
                ),
                i("treibergestützte Prognosen"),
                t(
                  ", Budgets und Vorstandsberichte, auf deren Basis Führungskräfte entscheiden. Verantwortete die Planung eines Geschäfts mit ",
                ),
                b("420 Mio. €"),
                t(
                  " Umsatz und verkürzte den monatlichen Prognosezyklus von 9 auf 4 Tage. CFA Charterholder mit sehr guten Kenntnissen in Excel, SQL und Power BI.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-business-de-experience-1",
          fields: {
            title: plain("Senior Finanzanalystin, FP&A"),
            company: plain("Mainquell Lebensmittel"),
            location: plain("Frankfurt am Main, Deutschland"),
            companyContext: plain(
              "Hersteller verpackter Lebensmittel mit 420 Mio. € Jahresumsatz",
            ),
            website: plain("mainquell.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Verantwortlich für das Jahresbudget und den "),
                  b("3-Jahres-Plan"),
                  t(" der Snack-Sparte mit "),
                  b("420 Mio. €"),
                  t(" Umsatz und 14 Kostenstellen."),
                ),
                li(
                  t(
                    "Baute die rollierende Prognose zu einem treibergestützten Modell um und steigerte die Genauigkeit innerhalb von zwei Quartalen von 88 % auf ",
                  ),
                  b("96 %"),
                  t("."),
                ),
                li(
                  t("Fand "),
                  b("6,8 Mio. €"),
                  t(
                    " Einsparungen bei den Handelsausgaben durch eine ROI-Analyse der Aktionen, die Vertrieb und Marketing übernahmen.",
                  ),
                ),
                li(
                  t(
                    "Verkürzte den monatlichen Prognosezyklus von 9 Tagen auf ",
                  ),
                  b("4 Tage"),
                  t(" durch automatisierte Datenabzüge mit SQL und Power BI."),
                ),
                li(
                  t(
                    "Präsentiere die Quartalsergebnisse dem CFO und dem Aufsichtsrat und betreue zwei Junior-Analysten.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-de-experience-2",
          fields: {
            title: plain("Finanzanalystin"),
            company: plain("Nordlicht Logistik"),
            location: plain("Hannover, Deutschland"),
            companyContext: plain("Regionaler Frachtspediteur mit 1.200 Lkw"),
            website: plain("nordlicht-logistik.example.com"),
            startDate: plain("Aug 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("Modellierte die Rentabilität von "),
                  b("220"),
                  t(
                    " Frachtrouten und passte die Preise der 30 schwächsten an. Das brachte ",
                  ),
                  b("3,1 Mio. €"),
                  t(" zusätzliche Marge."),
                ),
                li(
                  t(
                    "Erstellte den Investitionsplan für eine Flottenerneuerung über ",
                  ),
                  b("45 Mio. €"),
                  t(
                    ", mit Szenarien für Leasing und Kauf, die der CFO prüfte.",
                  ),
                ),
                li(
                  t(
                    "Senkte die Abweichung zwischen Budget und tatsächlichen Kraftstoffkosten von 11 % auf ",
                  ),
                  b("4 %"),
                  t(" mit einem wöchentlichen Absicherungs-Dashboard."),
                ),
                li(
                  t("Unterstützte die "),
                  link(
                    "Studie zur Elektrifizierung der Flotte",
                    "https://example.com/nordlicht-ev-studie",
                  ),
                  t(" mit einem Modell der Gesamtbetriebskosten."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-de-experience-3",
          fields: {
            title: plain("Buchhalterin"),
            company: plain("Taunus Capital Partners"),
            location: plain("Frankfurt am Main, Deutschland"),
            companyContext: plain(""),
            website: plain("taunus-capital.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("Schloss monatlich die Bücher von "),
                  b("12"),
                  t(
                    " Beteiligungsgesellschaften ab und stimmte die konzerninternen Salden auf null ab.",
                  ),
                ),
                li(
                  t("Automatisierte die Konsolidierungsmappe und sparte "),
                  b("15 Stunden"),
                  t(" je Abschluss."),
                ),
                li(
                  t(
                    "Unterstützte zwei externe Prüfungen ohne wesentliche Feststellungen.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-de-internship",
      type: "internship",
      title: "Praktika",
      entries: [
        {
          id: "persona-business-de-internship-1",
          fields: {
            title: plain("Praktikantin Finanzen (Sommer)"),
            company: plain("Rotstein Bank"),
            location: plain("Stuttgart, Deutschland"),
            companyContext: plain("Regionale Privatkundenbank"),
            website: plain("rotsteinbank.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Analysierte "),
                  b("1.500"),
                  t(
                    " Kreditakten kleiner Unternehmen und markierte 40 mit unvollständigen Covenant-Daten.",
                  ),
                ),
                li(
                  t("Erstellte eine "),
                  b("12-Monats-Prognose"),
                  t(
                    " der Einlagen, die das Filialteam für die Liquiditätsplanung nutzte.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-business-de-education-1",
          fields: {
            institution: plain("Frankfurt School of Finance & Management"),
            degree: plain("MBA, Corporate Finance (berufsbegleitend)"),
            location: plain("Frankfurt am Main, Deutschland"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Abschluss mit Auszeichnung. Schwerpunkte: Unternehmensbewertung, Kapitalstruktur und Finanzmodellierung. Finalistin im nationalen Case-Wettbewerb.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-de-education-2",
          fields: {
            institution: plain("Universität Mannheim"),
            degree: plain(
              "B.Sc. Betriebswirtschaftslehre, Schwerpunkt Finance",
            ),
            location: plain("Mannheim, Deutschland"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Abschlussnote 1,7. Sechs Semester auf der Bestenliste. Kassenwartin des Investmentclubs, der einen Studierendenfonds von ",
                ),
                b("80.000 €"),
                t(" verwaltete."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-de-certifications",
      type: "certifications",
      title: "Zertifikate",
      entries: [
        {
          id: "persona-business-de-certifications-1",
          fields: {
            name: plain("Chartered Financial Analyst (CFA)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-de-certifications-2",
          fields: {
            name: plain("Financial Modeling & Valuation Analyst (FMVA)"),
            issuer: plain("Corporate Finance Institute"),
            url: plain("corporatefinanceinstitute.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-de-skills-1",
          fields: {
            name: plain("Finanzmodellierung"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-de-skills-2",
          fields: {
            name: plain("Budgetierung und Prognosen"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-de-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-de-skills-4",
          fields: {
            name: plain("Abweichungsanalyse"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-business-de-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-de-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-de-skills-7",
          fields: {
            name: plain("SAP und Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-de-skills-8",
          fields: {
            name: plain("Unternehmensbewertung (DCF, Multiples)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-business-de-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "persona-business-de-languages-3",
          fields: { name: plain("Französisch"), level: plain("Basic") },
        },
      ],
    },
  ],
};
