import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Beispiellebenslauf: Anna Schulz, Pflegefachkraft auf der Intensivstation (Köln, Deutschland). */
export const PERSONA_HEALTHCARE_DE: Resume = {
  id: "persona-healthcare-de",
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
      firstName: plain("Anna"),
      lastName: plain("Schulz"),
      jobTitle: plain("Pflegefachkraft Intensivpflege"),
      email: plain("anna.schulz@example.com"),
      phone: plain("+4915112345142"),
      city: plain("Köln"),
      province: plain("Nordrhein-Westfalen"),
      country: plain("Deutschland"),
    },
    links: [
      {
        id: "persona-healthcare-de-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/annaschulzpflege",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-healthcare-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Pflegefachfrau mit "),
                b("7 Jahren"),
                t(
                  " Erfahrung in der Intensivpflege auf internistischen und chirurgischen Stationen. Sicher in Beatmungsmanagement, Katecholamintherapie und Reanimationsteams, mit durchgehend ",
                ),
                i("sicherer und ruhiger Versorgung"),
                t(
                  " unter Druck. Begleitet neue Pflegekräfte und leitet Stationsprojekte, die krankenhausassoziierte Infektionen senken.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-healthcare-de-experience-1",
          fields: {
            title: plain("Schichtleitung, internistische Intensivstation"),
            company: plain("Klinikum Köln-Mitte"),
            location: plain("Köln, Deutschland"),
            companyContext: plain(
              "Überregionales Traumazentrum mit 640 Betten",
            ),
            website: plain("klinikum-koeln-mitte.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Leite ein Team aus "),
                  b("12 Pflegekräften"),
                  t(
                    " pro Schicht auf einer Station mit 24 Betten und verteile die Patienten nach Pflegeaufwand und Qualifikation.",
                  ),
                ),
                li(
                  t(
                    "Leitete gemeinsam ein Maßnahmenpaket zur Katheterpflege, das die zentralvenösen Katheterinfektionen in 12 Monaten um ",
                  ),
                  b("38 %"),
                  t(" senkte, von 1,6 auf 1,0 je 1.000 Kathetertage."),
                ),
                li(
                  t(
                    "Übernehme Einsätze des Reanimationsteams, mit einer Teambilanz von ",
                  ),
                  b("94 %"),
                  t(
                    " Rückkehr des Spontankreislaufs bei beobachteten Herzstillständen.",
                  ),
                ),
                li(
                  t("Begleite "),
                  b("9 neue Pflegefachkräfte"),
                  t(
                    " ein, und alle 9 bestanden die 12-wöchige Kompetenzprüfung.",
                  ),
                ),
                li(
                  t(
                    "Zeige Angehörigen, wie sie Monitore und Pflegepläne lesen, und steigerte die Zufriedenheit der Angehörigen auf der Station von 82 auf ",
                  ),
                  b("91"),
                  t("."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-de-experience-2",
          fields: {
            title: plain("Pflegefachkraft, chirurgische Intensivstation"),
            company: plain("Universitätsklinikum Rheinland"),
            location: plain("Köln, Deutschland"),
            companyContext: plain("Universitätsklinikum mit 520 Betten"),
            website: plain("uniklinik-rheinland.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Versorgte pro Schicht "),
                  b("2 schwer kranke Patienten"),
                  t(
                    " nach Herz-, Thorax- und Transplantationschirurgie, mit kontinuierlicher Nierenersatztherapie und ECMO-Unterstützung.",
                  ),
                ),
                li(
                  t(
                    "Wechselte in der Pandemie ins Verstärkungsteam und betreute gemeinsam mit den Atmungstherapeuten bis zu ",
                  ),
                  b("6 beatmete Patienten in Bauchlage"),
                  t(" pro Schicht."),
                ),
                li(
                  t(
                    "Entwickelte eine Checkliste für Schmerz- und Sedierungsmanagement, die die mittlere Beatmungsdauer um ",
                  ),
                  b("1,4 Tage"),
                  t(" verkürzte."),
                ),
                li(
                  t(
                    "Dokumentierte in der elektronischen Patientenakte mit unter 2 % Fehlern in den Audits über 4 Quartale.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-de-experience-3",
          fields: {
            title: plain("Pflegefachkraft, Normalstation"),
            company: plain("St.-Marien-Krankenhaus"),
            location: plain("Köln, Deutschland"),
            companyContext: plain("Stadtkrankenhaus mit 210 Betten"),
            website: plain("marien-krankenhaus-koeln.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Betreute "),
                  b("5 bis 6 Patienten"),
                  t(
                    " auf einer Station mit 32 Betten, mit über 98 % pünktlicher Medikamentengabe.",
                  ),
                ),
                li(
                  t(
                    "Führte Visiten zur Frühmobilisation ein, die die Stürze von Patienten im ersten Jahr um ",
                  ),
                  b("27 %"),
                  t(" senkten."),
                ),
                li(
                  t(
                    "Erklärte Patienten und Angehörigen die Entlassplanung und senkte die 30-Tage-Wiederaufnahmen der Station um ",
                  ),
                  b("11 %"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-internship",
      type: "internship",
      title: "Praktika",
      entries: [
        {
          id: "persona-healthcare-de-internship-1",
          fields: {
            title: plain("Pflegestudentin, Praxiseinsatz Intensivpflege"),
            company: plain("Klinikum Köln-Mitte"),
            location: plain("Köln, Deutschland"),
            companyContext: plain("Überregionales Traumazentrum"),
            website: plain("klinikum-koeln-mitte.example.com"),
            startDate: plain("Jan 2017"),
            endDate: plain("May 2017"),
            description: prose(
              ul(
                li(
                  t("Absolvierte "),
                  b("180 betreute Stunden"),
                  t(
                    " auf der kardiochirurgischen Intensivstation und pflegte postoperative Patienten unter Anleitung einer Praxisanleiterin.",
                  ),
                ),
                li(
                  t(
                    "Stellte eine Fallstudie zur Delirprävention vor, die die Station in ihre Einarbeitungsmappe aufnahm.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-de-internship-2",
          fields: {
            title: plain("Pflegestudentin, Einsatz in der Notaufnahme"),
            company: plain("St.-Marien-Krankenhaus"),
            location: plain("Köln, Deutschland"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Dec 2016"),
            description: prose(
              ul(
                li(
                  t("Übte Triage und Wundversorgung in "),
                  b("120 betreuten Stunden"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-organizations",
      type: "organizations",
      title: "Engagement",
      entries: [
        {
          id: "persona-healthcare-de-organizations-1",
          fields: {
            role: plain("Ehrenamtliche Pflegefachfrau"),
            organization: plain("Gesundheitstag Köln-Nippes"),
            startDate: plain("Apr 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Organisiere jedes Frühjahr kostenlose Blutdruck- und Blutzuckertests für rund ",
                  ),
                  b("300 Anwohner"),
                  t("."),
                ),
                li(
                  t(
                    "Verweise Anwohner mit erhöhten Werten an Hausarztpraxen in ihrer Nähe.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-de-organizations-2",
          fields: {
            role: plain("Ausbilderin, Woche der Wiederbelebung"),
            organization: plain("Pflegekammer Nordrhein-Westfalen"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Schulte über "),
                  b("400 Bürgerinnen und Bürger"),
                  t(
                    " in Herz-Lungen-Wiederbelebung und im Umgang mit dem automatisierten externen Defibrillator.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-healthcare-de-education-1",
          fields: {
            institution: plain("Universität Witten/Herdecke"),
            degree: plain("M.Sc. Pflegepädagogik"),
            location: plain("Witten, Deutschland"),
            startDate: plain("2021"),
            endDate: plain("2023"),
            details: prose(
              p(
                t(
                  "Teilzeitstudium neben einer Vollzeitstelle. Abschlussarbeit: ein Simulationscurriculum für neue Pflegekräfte auf der Intensivstation, das heute zwei Kliniken nutzen. Siehe die ",
                ),
                link(
                  "Seite zum Studiengang",
                  "https://uni-wh.example.com/pflegepaedagogik",
                ),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-de-education-2",
          fields: {
            institution: plain("Katholische Hochschule NRW, Abteilung Köln"),
            degree: plain("B.Sc. Pflege"),
            location: plain("Köln, Deutschland"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Abschluss mit Auszeichnung (Note 1,3). Mitglied der Fachschaft Pflege und des Begabtenförderprogramms.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-certifications",
      type: "certifications",
      title: "Zertifikate",
      entries: [
        {
          id: "persona-healthcare-de-certifications-1",
          fields: {
            name: plain("Examen und Erlaubnis als Pflegefachfrau"),
            issuer: plain("Bezirksregierung Köln"),
            url: plain("bezreg-koeln.example.com/pflege"),
          },
        },
        {
          id: "persona-healthcare-de-certifications-2",
          fields: {
            name: plain("Fachweiterbildung Intensiv- und Anästhesiepflege"),
            issuer: plain("Deutsche Krankenhausgesellschaft (DKG)"),
            url: plain("dkg.example.com/fachweiterbildung"),
          },
        },
        {
          id: "persona-healthcare-de-certifications-3",
          fields: {
            name: plain("Advanced Life Support (ALS)"),
            issuer: plain("German Resuscitation Council (GRC)"),
            url: plain("grc.example.com/als"),
          },
        },
        {
          id: "persona-healthcare-de-certifications-4",
          fields: {
            name: plain("Basic Life Support (BLS) und AED"),
            issuer: plain("German Resuscitation Council (GRC)"),
            url: plain("grc.example.com/bls"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-de-skills-1",
          fields: {
            name: plain("Beatmungsmanagement"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-de-skills-2",
          fields: {
            name: plain("Hämodynamisches Monitoring"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-de-skills-3",
          fields: {
            name: plain("Katecholamin- und Sedierungsperfusoren"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-de-skills-4",
          fields: {
            name: plain("Kontinuierliche Nierenersatztherapie"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-de-skills-5",
          fields: {
            name: plain("ECMO-Pflege am Patientenbett"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-de-skills-6",
          fields: {
            name: plain("Reanimation und Notfallteams"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-de-skills-7",
          fields: {
            name: plain("Elektronische Patientenakte (ORBIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-de-skills-8",
          fields: {
            name: plain("Beratung von Patienten und Angehörigen"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-de-skills-9",
          fields: {
            name: plain("Anleitung und Stationsleitung"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-de-skills-10",
          fields: {
            name: plain("Hygienebündel zur Infektionsprävention"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-de-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "persona-healthcare-de-languages-3",
          fields: {
            name: plain("Deutsche Gebärdensprache"),
            level: plain("Basic"),
          },
        },
      ],
    },
  ],
};
