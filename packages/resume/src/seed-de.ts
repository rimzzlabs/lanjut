import { b, i, li, link, p, plain, prose, t, ul } from "./seed-runs";
import type { Resume } from "./types";
import { CURRENT_SCHEMA_VERSION } from "./types";

/** Das deutsche Beispiel, derselbe Lebenslauf wie `SEED_RESUME`. Daten und Niveaus bleiben in der englischen Speicherform: Die Dokumentsprache übersetzt sie beim Rendern. */
export const SEED_RESUME_DE: Resume = {
  id: "seed",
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
      firstName: plain("Lena"),
      lastName: plain("Schneider"),
      jobTitle: plain("Softwareentwicklerin"),
      email: plain("lena.schneider@example.com"),
      phone: plain("+4915112345678"),
      city: plain("Berlin"),
      province: plain("Berlin"),
      country: plain("Deutschland"),
    },
    links: [
      {
        id: "seed-link-website",
        platform: "website",
        url: "lenaschneider.dev",
      },
      {
        id: "seed-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/lenaschneider",
      },
      {
        id: "seed-link-github",
        platform: "github",
        url: "github.com/lenaschneider",
      },
    ],
  },
  sections: [
    {
      id: "seed-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "seed-summary-1",
          fields: {
            body: prose(
              p(
                t("Softwareentwicklerin mit "),
                b("über 8 Jahren"),
                t(
                  " Erfahrung in der Entwicklung zuverlässiger Webdienste und Anwendungen für Fintech und SaaS. Fundierte Kenntnisse in ",
                ),
                b("TypeScript"),
                t(", "),
                b("Go"),
                t(" und PostgreSQL, mit Fokus auf "),
                i("Systemzuverlässigkeit"),
                t(
                  " und messbare Ergebnisse. Erfahren in der Leitung von Projekten von der Idee bis zum Betrieb und in der Begleitung von Teams.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "seed-experience-1",
          fields: {
            title: plain("Senior-Softwareentwicklerin"),
            company: plain("Acme Corp"),
            location: plain("Berlin, Deutschland"),
            companyContext: plain(
              "B2B-Zahlungsplattform für 2 Millionen Händler",
            ),
            website: plain("acme.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Leitung der Migration eines Monolithen mit 200.000 Codezeilen zu typisierten Diensten, mit einem Rückgang der Produktionsstörungen um ",
                  ),
                  b("40 %"),
                  t("."),
                ),
                li(
                  t(
                    "Entwurf der Pipeline zum Zahlungsabgleich, mit einer Genauigkeit von ",
                  ),
                  b("99,99 %"),
                  t(" in jedem Abrechnungszyklus."),
                ),
                li(
                  t("Senkung der p95-Latenz der API um "),
                  b("55 %"),
                  t(" durch Abfrageoptimierung und Caching, von 480 ms auf "),
                  b("210 ms"),
                  t("."),
                ),
                li(
                  t(
                    "Entwicklung eines Echtzeit-Ereignisdienstes auf Basis von Kafka, der Dashboards für ",
                  ),
                  b("12.000"),
                  t(" wöchentlich aktive Nutzer speist."),
                ),
                li(
                  t("Pflege von "),
                  link("pg-jobs", "https://github.com/lenaschneider/pg-jobs"),
                  t(", einer Open-Source-Job-Queue für PostgreSQL mit "),
                  b("über 2.000 Sternen"),
                  t("."),
                ),
                li(
                  t(
                    "Mentoring von vier Entwicklern und Festlegung der Teamstandards für Code-Reviews, Tests und Deployments.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-2",
          fields: {
            title: plain("Softwareentwicklerin"),
            company: plain("Globex"),
            location: plain("Remote"),
            companyContext: plain(""),
            website: plain("globex.example.com"),
            startDate: plain("Jul 2018"),
            endDate: plain("Feb 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Entwicklung der Reporting-API hinter dem Analyse-Dashboard für Kunden, genutzt von ",
                  ),
                  b("12.000"),
                  t(" wöchentlich aktiven Nutzern."),
                ),
                li(
                  t(
                    "Einführung von CI-Pipelines und gemeinsamen Service-Vorlagen, mit rund ",
                  ),
                  b("30 %"),
                  t(" schnelleren Feature-Releases."),
                ),
                li(
                  t(
                    "Einbindung von Feature-Flags und A/B-Tests (GrowthBook), sodass jede Änderung schrittweise und messbar ausgerollt wurde.",
                  ),
                ),
                li(
                  t("Steigerung der Verfügbarkeit kritischer Dienste auf "),
                  b("99,95 %"),
                  t(
                    " mit Health-Checks, Wiederholungsversuchen und Bereitschafts-Handbüchern.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-3",
          fields: {
            title: plain("Junior-Softwareentwicklerin"),
            company: plain("Initech"),
            location: plain("Hamburg, Deutschland"),
            companyContext: plain(""),
            website: plain("initech.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("Jun 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Entwicklung interner Werkzeuge und REST-APIs in Node.js und PostgreSQL für Großkunden.",
                  ),
                ),
                li(
                  t(
                    "Automatisierung der Regressionstests, mit einer Verkürzung der manuellen Testzeit um ",
                  ),
                  b("20 %"),
                  t("."),
                ),
                li(
                  t(
                    "Veröffentlichung einer Bibliothek zur Datenvalidierung, die weiterhin in drei internen Anwendungen im Einsatz ist.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-internship",
      type: "internship",
      title: "Praktika",
      entries: [
        {
          id: "seed-internship-1",
          fields: {
            title: plain("Praktikantin in der Softwareentwicklung"),
            company: plain("Hooli"),
            location: plain("Stuttgart, Deutschland"),
            companyContext: plain(
              "Unternehmen für Unterhaltungselektronik mit vernetzten Produkten",
            ),
            website: plain("hooli.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Entwicklung einer API für Geräteeinstellungen in "),
                  b("Go"),
                  t(
                    ", die zum Ende des Sommers die gesamte Beta-Gruppe nutzte.",
                  ),
                ),
                li(
                  t(
                    "Verfassen der ersten Integrationstests des Teams, mit einer Abdeckung des gemeinsamen API-Pakets von ",
                  ),
                  b("70 %"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-projects",
      type: "projects",
      title: "Projekte",
      entries: [
        {
          id: "seed-projects-1",
          fields: {
            title: plain("pg-jobs"),
            company: plain("Gründerin und Maintainerin"),
            website: plain("github.com/lenaschneider/pg-jobs"),
            startDate: plain("2020"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Open-Source-Job-Queue für Node.js auf PostgreSQL mit "),
                  b("über 2.000 Sternen"),
                  t(" und mehr als 40 Mitwirkenden."),
                ),
                li(
                  t(
                    "Führt Hintergrundaufgaben produktiv in mehreren Zahlungs- und SaaS-Teams aus.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-organizations",
      type: "organizations",
      title: "Engagement",
      entries: [
        {
          id: "seed-organizations-1",
          fields: {
            role: plain("Organisatorin"),
            organization: plain("Berlin Backend Engineers Meetup"),
            startDate: plain("Jan 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Organisation monatlicher Vorträge für eine Community mit ",
                  ),
                  b("1.800 Mitgliedern"),
                  t(" und Koordination von Sprechern, Räumen und Sponsoren."),
                ),
                li(
                  t(
                    "Aufbau eines Lightning-Talk-Formats, das mehr als 30 Erstrednern eine Bühne gab.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-organizations-2",
          fields: {
            role: plain("Vorsitzende"),
            organization: plain("Programmierclub, TU Berlin"),
            startDate: plain("2016"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Wachstum des Clubs von 30 auf "),
                  b("120 Mitglieder"),
                  t(" und wöchentliche praktische Workshops."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "seed-education-1",
          fields: {
            institution: plain("Technische Universität Berlin"),
            degree: plain("B.Sc. Informatik"),
            location: plain("Berlin, Deutschland"),
            startDate: plain("2014"),
            endDate: plain("2018"),
            details: prose(
              p(
                t(
                  "Abschluss mit Auszeichnung (Note 1,3). Schwerpunkte: Mensch-Computer-Interaktion, verteilte Systeme und Algorithmen. Vorsitzende des Webentwicklungs-Clubs auf dem Campus.",
                ),
              ),
            ),
          },
        },
        {
          id: "seed-education-2",
          fields: {
            institution: plain("Recurse Center"),
            degree: plain("Residency in Softwareentwicklung"),
            location: plain("New York, NY"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Selbstgesteuerte Residency mit Schwerpunkt auf Systemprogrammierung, Compilern und Open-Source-Beiträgen.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-certifications",
      type: "certifications",
      title: "Zertifikate",
      entries: [
        {
          id: "seed-certifications-1",
          fields: {
            name: plain("AWS Certified Solutions Architect – Associate"),
            issuer: plain("Amazon Web Services"),
            url: plain("aws.amazon.com/verification"),
          },
        },
        {
          id: "seed-certifications-2",
          fields: {
            name: plain("Certified Kubernetes Application Developer (CKAD)"),
            issuer: plain("The Linux Foundation"),
            url: plain("training.linuxfoundation.org/certification/verify"),
          },
        },
        {
          id: "seed-certifications-3",
          fields: {
            name: plain("HashiCorp Certified: Terraform Associate"),
            issuer: plain("HashiCorp"),
            url: plain("hashicorp.com/certification"),
          },
        },
      ],
    },
    {
      id: "seed-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "seed-skills-1",
          fields: { name: plain("TypeScript"), level: plain("Expert") },
        },
        {
          id: "seed-skills-2",
          fields: { name: plain("Go"), level: plain("Expert") },
        },
        {
          id: "seed-skills-3",
          fields: { name: plain("PostgreSQL"), level: plain("Expert") },
        },
        {
          id: "seed-skills-4",
          fields: { name: plain("Node.js"), level: plain("Advanced") },
        },
        {
          id: "seed-skills-5",
          fields: {
            name: plain("GraphQL- und REST-APIs"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-6",
          fields: { name: plain("React"), level: plain("Advanced") },
        },
        {
          id: "seed-skills-7",
          fields: {
            name: plain("Testen (Playwright, Vitest)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-8",
          fields: {
            name: plain("Kafka und Event-Streaming"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-9",
          fields: {
            name: plain("AWS (ECS, RDS, S3)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-10",
          fields: {
            name: plain("CI/CD und Docker"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "seed-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "seed-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "seed-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "seed-languages-3",
          fields: {
            name: plain("Französisch"),
            level: plain("Conversational"),
          },
        },
      ],
    },
  ],
};
