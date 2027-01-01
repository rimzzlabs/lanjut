import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona auf Deutsch: Dr. Felix Wagner, Postdoktorand in den Umweltwissenschaften (Heidelberg). */
export const PERSONA_ACADEMIC_DE: Resume = {
  id: "persona-academic-de",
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
      firstName: plain("Felix"),
      lastName: plain("Wagner"),
      jobTitle: plain("Postdoktorand in den Umweltwissenschaften"),
      email: plain("felix.wagner@example.com"),
      phone: plain("+4917612345098"),
      city: plain("Heidelberg"),
      province: plain("Baden-Württemberg"),
      country: plain("Deutschland"),
    },
    links: [
      {
        id: "persona-academic-de-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0002-4417-0583",
      },
      {
        id: "persona-academic-de-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=fwagner",
      },
      {
        id: "persona-academic-de-link-website",
        platform: "website",
        url: "felixwagner.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-de-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-academic-de-summary-1",
          fields: {
            body: prose(
              p(
                t("Umweltwissenschaftler mit "),
                b("6 Jahren"),
                t(" Forschung zum "),
                b("Stickstoffkreislauf in Einzugsgebieten"),
                t(
                  " und zu den Folgen von Waldbränden für die Wasserqualität von Bächen. Autor von ",
                ),
                b("11 begutachteten Fachartikeln"),
                t(", mit Schwerpunkt auf "),
                i("Feldbeprobung im großen Maßstab"),
                t(
                  " und reproduzierbaren Datenpipelines in R und Python. Erfahren in der Leitung kleiner Feldteams, der Einwerbung von Drittmitteln und der Betreuung von Doktoranden.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-experience",
      type: "experience",
      title: "Berufserfahrung",
      entries: [
        {
          id: "persona-academic-de-experience-1",
          fields: {
            title: plain("Wissenschaftlicher Mitarbeiter (Postdoc)"),
            company: plain("Institut für Gewässerforschung Neckar"),
            location: plain("Heidelberg, Deutschland"),
            companyContext: plain(
              "Unabhängiges Institut für die Flusseinzugsgebiete in Südwestdeutschland",
            ),
            website: plain("igfn.example.com"),
            startDate: plain("Sep 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Leite eine "),
                  b("dreijährige"),
                  t(" Studie zum Nitrataustrag nach Waldbränden in "),
                  b("24 Quelleinzugsgebieten"),
                  t(", mit einem Team aus 2 Technikern und 4 Studierenden."),
                ),
                li(
                  t("Baute ein Sensornetz aus "),
                  b("60 Loggern"),
                  t(
                    " auf, das die Gewässerchemie alle 15 Minuten misst und die manuellen Probenfahrten um ",
                  ),
                  b("45 %"),
                  t(" senkte."),
                ),
                li(
                  t("Entwickelte ein offenes "),
                  link(
                    "R-Paket zur Bereinigung von Gewässerdaten",
                    "https://github.com/fwagner/gewaesserputz",
                  ),
                  t(", das heute "),
                  b("9 Forschungsgruppen"),
                  t(" nutzen."),
                ),
                li(
                  t("Warb als Mitantragsteller bei zwei Förderanträgen "),
                  b("280.000 €"),
                  t(" an Anschlussfinanzierung ein."),
                ),
                li(
                  t("Betreue "),
                  b("5 Doktoranden"),
                  t(
                    " und halte jedes Jahr einen Workshop zu Feldmethoden für 18 Teilnehmende.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-experience-2",
          fields: {
            title: plain("Wissenschaftlicher Mitarbeiter (Doktorand)"),
            company: plain(
              "Universität Heidelberg, Institut für Umweltwissenschaften",
            ),
            location: plain("Heidelberg, Deutschland"),
            companyContext: plain(""),
            website: plain("uni-heidelberg.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Untersuchte die Stickstoffretention in renaturierten Feuchtgebieten an ",
                  ),
                  b("12 Standorten"),
                  t(" über "),
                  b("4 Vegetationsperioden"),
                  t("."),
                ),
                li(
                  t("Analysierte über "),
                  b("8.000 Wasserproben"),
                  t(
                    " mit Ionenchromatographie und verkürzte die Datenverarbeitung durch eine skriptbasierte Pipeline von 3 Tagen auf ",
                  ),
                  b("6 Stunden"),
                  t("."),
                ),
                li(
                  t("Stellte Ergebnisse auf "),
                  b("7 nationalen Tagungen"),
                  t(
                    " vor und gewann 2021 den Preis für den besten Nachwuchsvortrag.",
                  ),
                ),
                li(
                  t("Schulte "),
                  b("10 Bachelorstudierende"),
                  t(" als Feldassistenten in Probenahme und Laborsicherheit."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-experience-3",
          fields: {
            title: plain("Technischer Assistent in der Forschung"),
            company: plain("Bodensee Ökologielabor"),
            location: plain("Konstanz, Deutschland"),
            companyContext: plain(""),
            website: plain("bodensee-oekolabor.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Jul 2017"),
            description: prose(
              ul(
                li(
                  t("Führte monatliche Wassergüteuntersuchungen an "),
                  b("15 Seen"),
                  t(" durch und pflegte eine "),
                  b("10-jährige"),
                  t(" Monitoring-Datenbank."),
                ),
                li(
                  t("Senkte Etikettierfehler bei Proben um "),
                  b("60 %"),
                  t(
                    " durch Flaschen mit Barcode und ein gemeinsames Probenprotokoll.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-education",
      type: "education",
      title: "Ausbildung",
      entries: [
        {
          id: "persona-academic-de-education-1",
          fields: {
            institution: plain("Universität Heidelberg"),
            degree: plain("Promotion in Umweltwissenschaften (Dr. rer. nat.)"),
            location: plain("Heidelberg, Deutschland"),
            startDate: plain("2017"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("Dissertation: "),
                i(
                  "Stickstoffretention in renaturierten Feuchtgebieten bei veränderten Niederschlägen",
                ),
                t(
                  ". Betreuer: Prof. Dr. Daniel Neumann. Gefördert durch ein nationales Promotionsstipendium.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-education-2",
          fields: {
            institution: plain("Universität Freiburg"),
            degree: plain("M.Sc. Ökologie"),
            location: plain("Freiburg, Deutschland"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Masterarbeit zur Phosphorbelastung kleiner Seen. Abschluss mit Auszeichnung.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-education-3",
          fields: {
            institution: plain("Universität Freiburg"),
            degree: plain("B.Sc. Umweltbiologie"),
            location: plain("Freiburg, Deutschland"),
            startDate: plain("2009"),
            endDate: plain("2013"),
            details: prose(
              p(
                t(
                  "Abschluss mit Auszeichnung (Note 1,1). Forschungsarbeit im Labor für aquatische Ökologie.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-publications",
      type: "custom",
      title: "Publikationen",
      variant: "list",
      entries: [
        {
          id: "persona-academic-de-publications-1",
          fields: {
            title: plain(
              "Auswirkungen von Waldbränden auf den Nitrataustrag aus bewaldeten Quellbächen",
            ),
            subtitle: plain("Zeitschrift für Hydrologie und Biogeochemie"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("Erstautor. "), b("38-mal"), t(" zitiert.")),
            ),
          },
        },
        {
          id: "persona-academic-de-publications-2",
          fields: {
            title: plain(
              "Sensornetze für die kontinuierliche Gewässerchemie: Erfahrungen aus drei Feldsaisons",
            ),
            subtitle: plain("Umweltmonitoring und Methoden"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Gemeinsam mit 6 Mitwirkenden verfasst. Siehe den "),
                link("offenen Datensatz", "https://example.com/data/gewaesser"),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-publications-3",
          fields: {
            title: plain(
              "Stickstoffretention in renaturierten Feuchtgebieten bei variablen Niederschlägen",
            ),
            subtitle: plain("Briefe zur Ökologischen Renaturierung"),
            startDate: plain("2022"),
            endDate: plain("2022"),
            description: prose(
              p(t("Erstautor. Basiert auf der Doktorarbeit.")),
            ),
          },
        },
        {
          id: "persona-academic-de-publications-4",
          fields: {
            title: plain("Phosphorbelastung in kleinen Voralpenseen"),
            subtitle: plain("Rundschau der Süßwasserforschung"),
            startDate: plain("2016"),
            endDate: plain("2016"),
            description: prose(
              p(t("Zweitautor, aus der Masterarbeit hervorgegangen.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-grants",
      type: "custom",
      title: "Förderungen und Preise",
      variant: "list",
      entries: [
        {
          id: "persona-academic-de-grants-1",
          fields: {
            title: plain("Förderung für Nachwuchsforschende"),
            subtitle: plain("Nationale Stiftung für Umweltwissenschaften"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(
                b("160.000 €"),
                t(
                  " über 3 Jahre für die Studie zur Wasserqualität nach Waldbränden.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-grants-2",
          fields: {
            title: plain("Bester Nachwuchsvortrag"),
            subtitle: plain("Jahrestagung der Gesellschaft für Gewässerkunde"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(
                t("Ausgewählt unter "),
                b("140"),
                t(" Vorträgen von Nachwuchsforschenden."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-grants-3",
          fields: {
            title: plain("Promotionsstipendium"),
            subtitle: plain("Nationaler Forschungsrat"),
            startDate: plain("2018"),
            endDate: plain("2018"),
            description: prose(
              p(t("Drei Jahre volle Förderung für die Doktorarbeit.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-organizations",
      type: "organizations",
      title: "Lehre und Engagement",
      entries: [
        {
          id: "persona-academic-de-organizations-1",
          fields: {
            role: plain("Gutachter"),
            organization: plain("Zeitschrift für Hydrologie und Biogeochemie"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Begutachtete "),
                  b("14 Manuskripte"),
                  t(" zu Gewässerchemie und Einzugsgebietsmodellierung."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-de-organizations-2",
          fields: {
            role: plain("Wissenschaftliche Hilfskraft in der Lehre"),
            organization: plain(
              "Universität Heidelberg, Einführung in die Umweltdatenanalyse",
            ),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Leitete R-Übungen für jährlich "),
                  b("60 Studierende"),
                  t(" und überarbeitete die Übungsaufgaben des Kurses."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-skills",
      type: "skills",
      title: "Kenntnisse",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-de-skills-1",
          fields: { name: plain("R und tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-de-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-de-skills-3",
          fields: {
            name: plain("Statistische Modellierung"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-de-skills-4",
          fields: {
            name: plain("Hydrochemie und Laboranalytik"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-de-skills-5",
          fields: {
            name: plain("GIS (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-de-skills-6",
          fields: {
            name: plain("Sensornetze und Feldmesstechnik"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-de-skills-7",
          fields: {
            name: plain("Drittmittelanträge schreiben"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-de-skills-8",
          fields: {
            name: plain("Wissenschaftliches Schreiben"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-de-skills-9",
          fields: {
            name: plain("Reproduzierbare Forschung (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-de-skills-10",
          fields: {
            name: plain("Betreuung von Studierenden"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-academic-de-languages",
      type: "languages",
      title: "Sprachen",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-de-languages-1",
          fields: { name: plain("Deutsch"), level: plain("Native") },
        },
        {
          id: "persona-academic-de-languages-2",
          fields: { name: plain("Englisch"), level: plain("Professional") },
        },
        {
          id: "persona-academic-de-languages-3",
          fields: { name: plain("Spanisch"), level: plain("Basic") },
        },
      ],
    },
  ],
};
