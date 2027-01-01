import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Kreatives Beispiel auf Deutsch: Mia Hoffmann, Art Directorin und Markendesignerin in Hamburg. */
export const PERSONA_CREATIVE_DE: Resume = {
  id: "persona-creative-de",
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
      firstName: plain("Mia"),
      lastName: plain("Hoffmann"),
      jobTitle: plain("Senior-Markendesignerin"),
      email: plain("mia.hoffmann@example.com"),
      phone: plain("+4917012345678"),
      city: plain("Hamburg"),
      province: plain("Hamburg"),
      country: plain("Deutschland"),
    },
    links: [
      {
        id: "persona-creative-de-link-behance",
        platform: "behance",
        url: "behance.net/miahoffmann",
      },
      {
        id: "persona-creative-de-link-website",
        platform: "website",
        url: "miahoffmann.example.com",
      },
      {
        id: "persona-creative-de-link-instagram",
        platform: "instagram",
        url: "instagram.com/mia.hoffmann.studio",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-creative-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Markendesignerin mit "),
                b("9 Jahren"),
                t(
                  " Erfahrung in Identitäten, Editorial-Systemen und Launch-Kampagnen für Konsumgüter- und Kulturkunden. Bekannt dafür, aus einem vagen Briefing eine ",
                ),
                i("klare visuelle Stimme"),
                t(
                  " zu machen, die Teams anwenden können, auch ohne dass eine Designerin im Raum ist. Stark in Typografie, Art Direction und Strategie aus Workshops.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-creative-de-experience-1",
          fields: {
            title: plain("Senior-Markendesignerin"),
            company: plain("Studio Elbe"),
            location: plain("Hamburg"),
            companyContext: plain(
              "Unabhängiges Branding-Studio mit 24 Designern und Strategen",
            ),
            website: plain("studioelbe.example.com"),
            startDate: plain("Feb 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Leitung von Identitätsprojekten, von der Recherche bis zum Markenhandbuch, für ",
                  ),
                  b("12 Kunden"),
                  t(
                    " pro Jahr, von Gastronomie-Start-ups bis zu regionalen Museen.",
                  ),
                ),
                li(
                  t(
                    "Neugestaltung der Vorlage für Markenhandbücher des Studios, mit einer Verkürzung der Lieferzeit um ",
                  ),
                  b("35 %"),
                  t(" und von vier auf zwei Feedbackrunden mit dem Kunden."),
                ),
                li(
                  t(
                    "Art Direction einer Saisonkampagne für eine Getränkemarke, die ",
                  ),
                  b("2,4 Millionen"),
                  t(" Menschen erreichte und den Abverkauf im Regal um "),
                  b("18 %"),
                  t(" steigerte."),
                ),
                li(
                  t(
                    "Leitung zweitägiger Workshops zu Naming und Positionierung mit Gründern und Verfassen der anschließenden Strategiepräsentation.",
                  ),
                ),
                li(
                  t(
                    "Mentoring von drei Junior-Designern und Prüfung aller Typografie- und Farbentscheidungen vor der Präsentation beim Kunden.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-de-experience-2",
          fields: {
            title: plain("Markendesignerin"),
            company: plain("Agentur Alster"),
            location: plain("Bremen"),
            companyContext: plain(""),
            website: plain("agenturalster.example.com"),
            startDate: plain("Jun 2018"),
            endDate: plain("Jan 2021"),
            description: prose(
              ul(
                li(
                  t("Gestaltung visueller Systeme für mehr als "),
                  b("20"),
                  t(
                    " Marken aus Handel und Gastgewerbe, mit Logos, Verpackungen und Leitsystemen.",
                  ),
                ),
                li(
                  t(
                    "Entwicklung eines modularen Verpackungssystems für eine Teemarke, das die Druckkosten um ",
                  ),
                  b("22 %"),
                  t(" senkte, bei "),
                  b("14 Artikeln"),
                  t("."),
                ),
                li(
                  t(
                    "Zusammenarbeit mit Textern an den Tonalitätsleitfäden, die Vertrieb und Kundenservice nutzen.",
                  ),
                ),
                li(
                  t("Wöchentliche Präsentation von Entwürfen vor Kunden, mit "),
                  b("7 von 9"),
                  t(" gewonnenen Pitches in meinem letzten Jahr."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-de-experience-3",
          fields: {
            title: plain("Junior-Grafikdesignerin"),
            company: plain("Verlag Rosenhof"),
            location: plain("Lübeck"),
            companyContext: plain(""),
            website: plain("verlagrosenhof.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("May 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Satz von Büchern, Plakaten und einem Quartalsmagazin in InDesign für einen unabhängigen Verlag.",
                  ),
                ),
                li(
                  t(
                    "Aufbereitung druckfertiger Dateien und Prüfung von mehr als ",
                  ),
                  b("60"),
                  t(" Titeln ohne Fehler im Nachdruck."),
                ),
                li(
                  t(
                    "Neugestaltung des Magazinrasters, die die Abonnements im ersten Jahr um ",
                  ),
                  b("12 %"),
                  t(" steigerte."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-creative-de-education-1",
          fields: {
            institution: plain("HAW Hamburg"),
            degree: plain("B.A. Kommunikationsdesign"),
            location: plain("Hamburg"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Abschluss mit Auszeichnung. Bachelorarbeit über "),
                i("Leitsysteme für kleine Museen"),
                t(". Tutorin im Typografie-Workshop."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-de-education-2",
          fields: {
            institution: plain("Typografie-Werkstatt Nord"),
            degree: plain("Zertifikat Fortgeschrittene Typografie"),
            location: plain("Hamburg"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Berufsbegleitender Kurs zu Schriftgestaltung, Lettering und variablen Schriften.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-de-projects",
      type: "projects",
      title: "Projekte",
      entries: [
        {
          id: "persona-creative-de-projects-1",
          fields: {
            title: plain("Rebranding Kaffeehaus am Hafen"),
            company: plain("Leitende Designerin"),
            website: plain("miahoffmann.example.com/kaffeehaus-am-hafen"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Erneuerung der Identität, der Verpackung und von "),
                  b("6"),
                  t(" Filialen einer regionalen Rösterei."),
                ),
                li(
                  t("Plus von "),
                  b("27 %"),
                  t(" bei der Kundenfrequenz im Quartal nach dem Launch."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-de-projects-2",
          fields: {
            title: plain("Plakatreihe Offene Ateliers"),
            company: plain("Art Directorin"),
            website: plain("miahoffmann.example.com/offene-ateliers"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Leitung einer jährlichen Plakatreihe für ein Kollektiv von ",
                  ),
                  b("40 Ateliers"),
                  t(", gedruckt in zwei Farben."),
                ),
                li(
                  t("Gesamte Reihe unter "),
                  link(
                    "miahoffmann.example.com",
                    "https://miahoffmann.example.com/offene-ateliers",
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
      id: "persona-creative-de-awards",
      type: "custom",
      variant: "list",
      title: "Auszeichnungen",
      entries: [
        {
          id: "persona-creative-de-awards-1",
          fields: {
            title: plain("Goldpreis, Verpackungsdesign"),
            subtitle: plain("Norddeutscher Designpreis"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Für das System des Kaffeehauses am Hafen, gewählt aus "),
                b("310"),
                t(" Einreichungen."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-de-awards-2",
          fields: {
            title: plain("Nachwuchsdesignerin des Jahres"),
            subtitle: plain("Kreativverband Hamburg"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(
              p(
                t(
                  "Auszeichnung für die Teeverpackungslinie der Agentur Alster.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-de-skills-1",
          fields: { name: plain("Markenidentität"), level: plain("Expert") },
        },
        {
          id: "persona-creative-de-skills-2",
          fields: { name: plain("Typografie"), level: plain("Expert") },
        },
        {
          id: "persona-creative-de-skills-3",
          fields: {
            name: plain("Art Direction"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-de-skills-4",
          fields: {
            name: plain("Verpackungsdesign"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-de-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-de-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-de-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-de-skills-8",
          fields: {
            name: plain("Grundkenntnisse Motion (After Effects)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-de-skills-9",
          fields: {
            name: plain("Workshop-Moderation"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-de-skills-10",
          fields: {
            name: plain("Zusammenarbeit mit Textern"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-creative-de-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "persona-creative-de-languages-3",
          fields: { name: plain("Spanisch"), level: plain("Basic") },
        },
      ],
    },
  ],
};
