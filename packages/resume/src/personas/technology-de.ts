import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona auf Deutsch: Jonas Weber, Data Scientist (München). */
export const PERSONA_TECHNOLOGY_DE: Resume = {
  id: "persona-technology-de",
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
      firstName: plain("Jonas"),
      lastName: plain("Weber"),
      jobTitle: plain("Data Scientist"),
      email: plain("jonas.weber@example.com"),
      phone: plain("+4915212345678"),
      city: plain("München"),
      province: plain("Bayern"),
      country: plain("Deutschland"),
    },
    links: [
      {
        id: "persona-technology-de-link-github",
        platform: "github",
        url: "github.com/jweber",
      },
      {
        id: "persona-technology-de-link-kaggle",
        platform: "kaggle",
        url: "kaggle.com/jweber",
      },
      {
        id: "persona-technology-de-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/jonasweber",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-technology-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Data Scientist mit "),
                b("über 7 Jahren"),
                t(
                  " Erfahrung darin, unordentliche Produkt- und Transaktionsdaten in Modelle für den Produktivbetrieb zu verwandeln. Stark in ",
                ),
                b("Python"),
                t(", "),
                b("SQL"),
                t(" und "),
                i("Kausalinferenz"),
                t(
                  ", mit Erfahrung in Prognose- und Ranking-Systemen, die Umsatz und Kundenbindung verbessert haben. Erfahren darin, ein Projekt von der ersten Abfrage bis zum Monitoring im Betrieb zu verantworten.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-technology-de-experience-1",
          fields: {
            title: plain("Senior Data Scientist"),
            company: plain("Analytik Isar"),
            location: plain("München, Deutschland"),
            companyContext: plain(
              "Analyseplattform für den Einzelhandel mit 600 Filialen",
            ),
            website: plain("analytikisar.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Entwicklung eines Nachfrageprognose-Modells mit Gradient-Boosting, das Fehlbestände in ",
                  ),
                  b("600"),
                  t(" Filialen um "),
                  b("18 %"),
                  t(" senkte."),
                ),
                li(
                  t(
                    "Aufbau eines Experimentier-Frameworks mit CUPED-Varianzreduktion, das die durchschnittliche Testdauer von 21 Tagen auf ",
                  ),
                  b("12 Tage"),
                  t(" verkürzte."),
                ),
                li(
                  t(
                    "Umstellung eines nächtlichen Batch-Prozesses auf eine Streaming-Pipeline, mit einer Senkung der Vorhersage-Latenz von 6 Stunden auf ",
                  ),
                  b("4 Minuten"),
                  t("."),
                ),
                li(
                  t("Veröffentlichung des Open-Source-Toolkits "),
                  link(
                    "isar-forecast",
                    "https://github.com/jweber/isar-forecast",
                  ),
                  t(", eingesetzt von "),
                  b("5"),
                  t(" internen Teams."),
                ),
                li(
                  t("Mentoring von "),
                  b("3"),
                  t(
                    " Analysten und Festlegung der Team-Checkliste für Features, Datenlecks und Modellkarten.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-de-experience-2",
          fields: {
            title: plain("Data Scientist"),
            company: plain("Handelsgruppe Rhein"),
            location: plain("Köln, Deutschland"),
            companyContext: plain(""),
            website: plain("handelsgruppe-rhein.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Training eines Abwanderungsmodells mit "),
                  b("2,4 Millionen"),
                  t(" Kundenkonten, das die Reaktion auf Kampagnen um "),
                  b("22 %"),
                  t(" steigerte und jährlich "),
                  b("1,1 Mio. €"),
                  t(" an Rabatten einsparte."),
                ),
                li(
                  t(
                    "Entwicklung eines Produkt-Ranking-Modells für den Onlineshop, das die Warenkorbrate in einem A/B-Test um ",
                  ),
                  b("9 %"),
                  t(" erhöhte."),
                ),
                li(
                  t(
                    "Automatisierung des wöchentlichen Berichts für die Geschäftsführung mit dbt und SQL, mit einer Ersparnis von rund ",
                  ),
                  b("10 Stunden"),
                  t(" pro Woche für die Analysten."),
                ),
                li(
                  t("Entwicklung von Prüfungen zur "),
                  i("Datenqualität"),
                  t(", die "),
                  b("14"),
                  t(
                    " Schemaänderungen im Vorsystem erkannten, bevor sie die Dashboards erreichten.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-de-experience-3",
          fields: {
            title: plain("Datenanalyst"),
            company: plain("Gesundheit Franken"),
            location: plain("Nürnberg, Deutschland"),
            companyContext: plain(""),
            website: plain("gesundheitfranken.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t(
                    "Modellierung des Ausfallrisikos von Patienten mit logistischer Regression, mit einem Rückgang verpasster Termine um ",
                  ),
                  b("11 %"),
                  t(" in den Praxen."),
                ),
                li(
                  t("Aufbau von Tableau-Dashboards für "),
                  b("40"),
                  t(" Praxismanager und Ablösung von "),
                  b("30"),
                  t(" manuellen Tabellen."),
                ),
                li(
                  t(
                    "Bereinigung und Verknüpfung von Abrechnungsdaten aus drei Systemen, mit einer Trefferquote von ",
                  ),
                  b("97 %"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-de-projects",
      type: "projects",
      title: "Projekte",
      entries: [
        {
          id: "persona-technology-de-projects-1",
          fields: {
            title: plain("isar-forecast"),
            company: plain("Gründer und Maintainer"),
            website: plain("github.com/jweber/isar-forecast"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Open-Source-Toolkit für hierarchische Zeitreihenprognosen mit ",
                  ),
                  b("über 900"),
                  t(" Sternen auf GitHub."),
                ),
                li(
                  t(
                    "Enthält Backtesting, Vorhersageintervalle und eine kleine CLI für geplante Läufe.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-de-projects-2",
          fields: {
            title: plain("Kaggle Tabular Playground"),
            company: plain("Goldmedaille, Top 1 %"),
            website: plain("kaggle.com/jweber"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Platz "),
                  b("12 von 1.900"),
                  t(
                    " Teams mit einem gestapelten Ensemble und sorgfältiger Kreuzvalidierung.",
                  ),
                ),
                li(
                  t("Notebook zur Feature-Auswahl mit mehr als "),
                  b("3.000"),
                  t(" Upvotes."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-technology-de-education-1",
          fields: {
            institution: plain("Ludwig-Maximilians-Universität München"),
            degree: plain("M.Sc. Statistik"),
            location: plain("München, Deutschland"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Note 1,2. Masterarbeit über hierarchische Bayes-Modelle für dünn besetzte Verkaufsdaten. Tutor für angewandte Regression.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-de-education-2",
          fields: {
            institution: plain("Ludwig-Maximilians-Universität München"),
            degree: plain("B.Sc. Mathematik"),
            location: plain("München, Deutschland"),
            startDate: plain("2011"),
            endDate: plain("2015"),
            details: prose(
              p(t("Nebenfach Informatik. Abschluss mit Auszeichnung.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-de-certifications",
      type: "certifications",
      title: "Zertifikate",
      entries: [
        {
          id: "persona-technology-de-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("TensorFlow Certificate Program"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-de-certifications-2",
          fields: {
            name: plain("Professional Data Engineer"),
            issuer: plain("Cloud Skills Institute"),
            url: plain("cloudskills.example.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-technology-de-publications",
      type: "custom",
      variant: "list",
      title: "Veröffentlichungen und Vorträge",
      entries: [
        {
          id: "persona-technology-de-publications-1",
          fields: {
            title: plain("Varianzreduktion bei A/B-Tests im Einzelhandel"),
            subtitle: plain("Konferenz für Angewandte Statistik"),
            startDate: plain("Oct 2023"),
            endDate: plain("Oct 2023"),
            description: prose(
              p(
                t("Vortrag über "),
                b("CUPED"),
                t(" in der Praxis, mit einem Praxisbeispiel aus "),
                b("600"),
                t(" Filialen."),
              ),
            ),
          },
        },
        {
          id: "persona-technology-de-publications-2",
          fields: {
            title: plain("Hierarchische Prognosen im großen Maßstab"),
            subtitle: plain("Data-Science-Meetup München"),
            startDate: plain("Mar 2022"),
            endDate: plain("Mar 2022"),
            description: prose(
              p(
                t("Gastvortrag vor "),
                b("250"),
                t(
                  " Teilnehmenden über den Abgleich von Prognosen zwischen Filiale und Region.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-de-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-de-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-de-skills-3",
          fields: {
            name: plain("Versuchsplanung und Kausalinferenz"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-de-skills-4",
          fields: {
            name: plain("Zeitreihenprognose"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-de-skills-5",
          fields: {
            name: plain("XGBoost und LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-de-skills-6",
          fields: { name: plain("dbt und Airflow"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-de-skills-7",
          fields: {
            name: plain("Tableau und Looker"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-de-skills-8",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-de-skills-9",
          fields: {
            name: plain("MLflow und Modell-Monitoring"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-technology-de-skills-10",
          fields: { name: plain("R"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-technology-de-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "persona-technology-de-languages-3",
          fields: { name: plain("Spanisch"), level: plain("Basic") },
        },
      ],
    },
  ],
};
