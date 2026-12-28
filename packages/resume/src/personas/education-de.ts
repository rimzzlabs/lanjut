import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Beispiel-Lebenslauf: Lukas Fischer, Mathematiklehrer an einem Wiener Gymnasium (Wien, Österreich). */
export const PERSONA_EDUCATION_DE: Resume = {
  id: "persona-education-de",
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
      firstName: plain("Lukas"),
      lastName: plain("Fischer"),
      jobTitle: plain("Mathematiklehrer"),
      email: plain("lukas.fischer@example.com"),
      phone: plain("+436601234567"),
      city: plain("Wien"),
      province: plain("Wien"),
      country: plain("Österreich"),
    },
    links: [
      {
        id: "persona-education-de-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/lukasfischer",
      },
      {
        id: "persona-education-de-link-youtube",
        platform: "youtube",
        url: "youtube.com/@mathematikmitlukas",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-education-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Mathematiklehrer an einer AHS mit "),
                b("9 Jahren"),
                t(
                  " Unterrichtserfahrung in der Unter- und Oberstufe. Bekannt für ",
                ),
                i("klare Erklärungen"),
                t(
                  " und eine datenbasierte Planung, die die Ergebnisse verbessert: Seine Klassen übertrafen die Lernziele sechs Jahre in Folge. Sicher darin, eine Fachgruppe zu leiten, Lehramtsstudierende zu begleiten und Übungsmaterial zu erstellen, das die Schülerinnen und Schüler wirklich nutzen.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-education-de-experience-1",
          fields: {
            title: plain("Leiter der Fachgruppe Mathematik"),
            company: plain("Gymnasium Rosenhügel"),
            location: plain("Wien, Österreich"),
            companyContext: plain("Gemischtes Gymnasium mit 1.150 Schülern"),
            website: plain("rosenhuegel.example.com"),
            startDate: plain("Sep 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Leitung einer Fachgruppe mit "),
                  b("9 Lehrkräften"),
                  t(" und Gestaltung des Mathematiklehrplans für "),
                  b("1.150 Schüler"),
                  t(" der 1. bis 8. Klasse."),
                ),
                li(
                  t(
                    "Steigerung des Anteils der Schüler der 8. Schulstufe, die in der Mathematik-Standardüberprüfung den Standard erreichen, von ",
                  ),
                  b("61 %"),
                  t(" auf "),
                  b("78 %"),
                  t(" in drei Jahren."),
                ),
                li(
                  t(
                    "Einführung von Kurztests pro Semester und Lückenanalysen, die den Leistungsunterschied bei Schülern mit Förderbedarf um ",
                  ),
                  b("11 Punkte"),
                  t(" verringerten."),
                ),
                li(
                  t("Start eines Wahlpflichtfachs Mathematik mit "),
                  b("24 Schülern"),
                  t(" in den ersten zwei Jahren, die alle bestanden."),
                ),
                li(
                  t(
                    "Begleitung von Berufseinsteigern und wöchentliche Fachgruppenplanung, bei einer Teambindung von ",
                  ),
                  b("100 %"),
                  t(" in zwei Jahren."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-de-experience-2",
          fields: {
            title: plain("Mathematiklehrer"),
            company: plain("Gymnasium Donaufeld"),
            location: plain("Wien, Österreich"),
            companyContext: plain(""),
            website: plain("donaufeld.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2021"),
            description: prose(
              ul(
                li(
                  t(
                    "Mathematikunterricht in der Unter- und Oberstufe in fünf Klassen mit bis zu ",
                  ),
                  b("30 Schülern"),
                  t(
                    ", mit Leistungszuwächsen über dem österreichischen Durchschnitt in jedem Jahr.",
                  ),
                ),
                li(
                  t("Aufbau einer Sammlung von über "),
                  b("400"),
                  t(
                    " Übungsblättern und Lösungsschlüsseln, die heute an allen drei Partnerschulen im Einsatz ist.",
                  ),
                ),
                li(
                  t(
                    "Wöchentliche Lernstunde nach dem Unterricht, durch die sich ",
                  ),
                  b("85 %"),
                  t(" der Teilnehmenden um mindestens eine Note verbesserten."),
                ),
                li(
                  t("Aufnahme kurzer Erklärvideos für den Kanal "),
                  link(
                    "Mathematik mit Lukas",
                    "https://youtube.com/@mathematikmitlukas",
                  ),
                  t(", mit über 40.000 Aufrufen."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-de-experience-3",
          fields: {
            title: plain("Mathematiklehrer im Berufseinstieg"),
            company: plain("Stiftsgymnasium Nordberg"),
            location: plain("Klosterneuburg, Österreich"),
            companyContext: plain(""),
            website: plain("nordberg.example.com"),
            startDate: plain("Sep 2015"),
            endDate: plain("Aug 2017"),
            description: prose(
              ul(
                li(
                  t(
                    "Induktionsphase abgeschlossen, alle Unterrichtsbeobachtungen mit sehr gut oder gut bewertet.",
                  ),
                ),
                li(
                  t(
                    "Unterricht von der 1. bis zur 5. Klasse und Steigerung des Durchschnitts der Schularbeiten meiner 3. Klassen um ",
                  ),
                  b("9 %"),
                  t("."),
                ),
                li(
                  t(
                    "Koordination der Teilnahme am Känguru-Wettbewerb, die sich auf ",
                  ),
                  b("140 Schüler"),
                  t(" verdoppelte."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-education-de-education-1",
          fields: {
            institution: plain("Universität Wien"),
            degree: plain("Master of Education in Mathematik"),
            location: plain("Wien, Österreich"),
            startDate: plain("2014"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Abschluss mit Auszeichnung. Schulpraxis an zwei Gymnasien und ein Forschungsprojekt zu Abrufübungen in der 6. Klasse.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-de-education-2",
          fields: {
            institution: plain("Universität Wien"),
            degree: plain("Bachelor of Science in Mathematik"),
            location: plain("Wien, Österreich"),
            startDate: plain("2011"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Abschluss mit Auszeichnung. Bachelorarbeit zur Graphentheorie und ihrer Anwendung in der Stundenplanung.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-de-certifications",
      type: "certifications",
      title: "Zertifikate",
      entries: [
        {
          id: "persona-education-de-certifications-1",
          fields: {
            name: plain("Lehramt Sekundarstufe Mathematik"),
            issuer: plain("Bildungsdirektion für Wien"),
            url: plain("bildung.example.com/lehramt"),
          },
        },
        {
          id: "persona-education-de-certifications-2",
          fields: {
            name: plain("Schulung zu Kinderschutz und Prävention"),
            issuer: plain("Wiener Bildungspartnerschaft"),
            url: plain("bildungspartnerschaft.example.com/kinderschutz"),
          },
        },
        {
          id: "persona-education-de-certifications-3",
          fields: {
            name: plain("Lehrgang Schulentwicklung und mittlere Führung"),
            issuer: plain("Pädagogische Hochschule Wien"),
            url: plain("ph.example.com/lehrgang"),
          },
        },
      ],
    },
    {
      id: "persona-education-de-organizations",
      type: "organizations",
      title: "Engagement",
      entries: [
        {
          id: "persona-education-de-organizations-1",
          fields: {
            role: plain("Trainer"),
            organization: plain("Wiener Mathematik-Olympiade-Team"),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Training einer Gruppe von "),
                  b("16 Schülern"),
                  t(
                    ", die vier Jahre in Folge unter den ersten drei der Region landete.",
                  ),
                ),
                li(
                  t(
                    "Erstellung der wöchentlichen Aufgabenblätter und Organisation monatlicher Probewettbewerbe.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-de-organizations-2",
          fields: {
            role: plain("Ehrenamtlicher Nachhilfelehrer"),
            organization: plain("Lerncafé Donaukanal"),
            startDate: plain("2015"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Betreuung von "),
                  b("12 Schülern"),
                  t(" pro Semester in Mathematik und Lerntechniken."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-de-training",
      type: "custom",
      title: "Gehaltene Fortbildungen",
      variant: "list",
      entries: [
        {
          id: "persona-education-de-training-1",
          fields: {
            title: plain("Abrufübungen im Mathematikunterricht"),
            subtitle: plain("Pädagogische Hochschule Wien"),
            startDate: plain("Mar 2024"),
            endDate: plain("Mar 2024"),
            description: prose(
              ul(
                li(
                  t("Halbtägiger Workshop für "),
                  b("60 Lehrkräfte"),
                  t(", von den Teilnehmenden mit 4,8 von 5 bewertet."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-de-training-2",
          fields: {
            title: plain("Mentoring für Lehrkräfte im Berufseinstieg"),
            subtitle: plain("Gymnasium Rosenhügel"),
            startDate: plain("Sep 2022"),
            endDate: plain("Jul 2024"),
            description: prose(
              ul(
                li(
                  t("Programm mit "),
                  b("12 Sitzungen"),
                  t(" für 7 Lehramtsstudierende und Berufseinsteiger."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-de-skills-1",
          fields: {
            name: plain("Lehrplangestaltung"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-de-skills-2",
          fields: {
            name: plain("Mathematik und Zentralmatura"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-de-skills-3",
          fields: {
            name: plain("Leistungsbeurteilung und Datenanalyse"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-de-skills-4",
          fields: {
            name: plain("Klassenführung"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-de-skills-5",
          fields: {
            name: plain("Differenzierung und Inklusion"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-de-skills-6",
          fields: {
            name: plain("Mentoring von Lehrkräften"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-de-skills-7",
          fields: {
            name: plain("GeoGebra und Desmos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-de-skills-8",
          fields: {
            name: plain("Microsoft Excel"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-de-skills-9",
          fields: {
            name: plain("Produktion von Videolektionen"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-de-skills-10",
          fields: {
            name: plain("Kommunikation mit Eltern"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-education-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-education-de-languages-2",
          fields: { name: plain("Französisch"), level: plain("Intermediate") },
        },
        {
          id: "persona-education-de-languages-3",
          fields: { name: plain("Spanisch"), level: plain("Basic") },
        },
      ],
    },
  ],
};
