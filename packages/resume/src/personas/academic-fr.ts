import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Dre Hélène Garnier, chercheuse postdoctorante en sciences de l'environnement (France). */
export const PERSONA_ACADEMIC_FR: Resume = {
  id: "persona-academic-fr",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "fr",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Hélène"),
      lastName: plain("Garnier"),
      jobTitle: plain(
        "Chercheuse postdoctorante en sciences de l'environnement",
      ),
      email: plain("helene.garnier@example.com"),
      phone: plain("+33612345098"),
      city: plain("Toulouse"),
      province: plain("Haute-Garonne"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-academic-fr-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0001-7392-6045",
      },
      {
        id: "persona-academic-fr-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=hgarnier",
      },
      {
        id: "persona-academic-fr-link-website",
        platform: "website",
        url: "helenegarnier.example.fr",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-academic-fr-summary-1",
          fields: {
            body: prose(
              p(
                t("Chercheuse en sciences de l'environnement avec "),
                b("6 ans"),
                t(" d'expérience sur le "),
                b("cycle de l'azote"),
                t(" dans les bassins versants et la "),
                b("qualité de l'eau"),
                t(" des rivières méditerranéennes. Autrice de "),
                b("10 articles"),
                t(
                  " dans des revues à comité de lecture, avec un goût pour le ",
                ),
                i("travail de terrain"),
                t(
                  " et les analyses de données reproductibles. À l'aise pour encadrer des équipes, monter des demandes de financement et accompagner des doctorants.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-academic-fr-experience-1",
          fields: {
            title: plain("Chercheuse postdoctorante"),
            company: plain(
              "Institut de recherche sur les hydrosystèmes méditerranéens",
            ),
            location: plain("Toulouse, France"),
            companyContext: plain(
              "Institut public étudiant les rivières du sud-ouest de la France",
            ),
            website: plain("irhm.example.fr"),
            startDate: plain("Oct 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Pilote un projet de "),
                  b("3 ans"),
                  t(
                    " sur l'effet des sécheresses sur l'exportation d'azote dans ",
                  ),
                  b("20 bassins versants"),
                  t(", avec 2 techniciens et 3 doctorants."),
                ),
                li(
                  t("Déploie un réseau de "),
                  b("50 capteurs"),
                  t(
                    " qui mesurent la chimie de l'eau toutes les 15 minutes et réduit les campagnes de prélèvement manuel de ",
                  ),
                  b("40 %"),
                  t("."),
                ),
                li(
                  t("Développe un "),
                  link(
                    "package R de nettoyage des données de capteurs",
                    "https://github.com/hgarnier/riviere-propre",
                  ),
                  t(", utilisé par "),
                  b("8 équipes"),
                  t("."),
                ),
                li(
                  t("Obtient "),
                  b("220 000 €"),
                  t(
                    " de financement complémentaire comme co-porteuse de deux projets.",
                  ),
                ),
                li(
                  t("Encadre "),
                  b("4 doctorants"),
                  t(
                    " et anime chaque année un atelier de méthodes de terrain pour 16 participants.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-experience-2",
          fields: {
            title: plain("Doctorante contractuelle"),
            company: plain(
              "Université de Garonne-Sud, laboratoire d'écologie des milieux aquatiques",
            ),
            location: plain("Toulouse, France"),
            companyContext: plain(""),
            website: plain("ugs.example.fr"),
            startDate: plain("Sep 2018"),
            endDate: plain("Sep 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Étudie la rétention de l'azote dans des zones humides restaurées sur ",
                  ),
                  b("11 sites"),
                  t(" pendant "),
                  b("4 saisons"),
                  t("."),
                ),
                li(
                  t("Analyse "),
                  b("7 000 échantillons d'eau"),
                  t(" et passe de 3 jours à "),
                  b("5 heures"),
                  t(" de traitement grâce à une chaîne de scripts."),
                ),
                li(
                  t("Présente les résultats dans "),
                  b("6 congrès"),
                  t(" nationaux et internationaux."),
                ),
                li(
                  t("Forme "),
                  b("9 étudiants de licence"),
                  t(" aux prélèvements et à la sécurité en laboratoire."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-experience-3",
          fields: {
            title: plain("Ingénieure d'étude"),
            company: plain("Laboratoire départemental d'analyses de l'eau"),
            location: plain("Albi, France"),
            companyContext: plain(""),
            website: plain("lda81.example.fr"),
            startDate: plain("Sep 2016"),
            endDate: plain("Aug 2018"),
            description: prose(
              ul(
                li(
                  t("Réalise "),
                  b("250 analyses"),
                  t(
                    " d'eau par mois selon les normes de laboratoire en vigueur.",
                  ),
                ),
                li(
                  t("Réduit de "),
                  b("50 %"),
                  t(
                    " les erreurs d'étiquetage avec des étiquettes à code-barres.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-academic-fr-education-1",
          fields: {
            institution: plain("Université de Garonne-Sud"),
            degree: plain("Doctorat en sciences de l'environnement"),
            location: plain("Toulouse, France"),
            startDate: plain("2018"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("Thèse : "),
                i(
                  "Rétention de l'azote dans les zones humides restaurées sous contrainte hydrique",
                ),
                t(
                  ". Directeur : Prof. Antoine Delacroix. Contrat doctoral de l'école doctorale.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-education-2",
          fields: {
            institution: plain(
              "École nationale supérieure d'écologie appliquée",
            ),
            degree: plain(
              "Master en écologie et gestion des milieux aquatiques",
            ),
            location: plain("Montpellier, France"),
            startDate: plain("2014"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Mémoire sur les flux de phosphore dans les petits cours d'eau. Mention très bien.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-education-3",
          fields: {
            institution: plain("Université de Garonne-Sud"),
            degree: plain(
              "Licence en biologie des organismes et des écosystèmes",
            ),
            location: plain("Toulouse, France"),
            startDate: plain("2011"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Mention bien. Stage de recherche de 3 mois en écologie aquatique.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-publications",
      type: "custom",
      title: "Publications",
      variant: "list",
      entries: [
        {
          id: "persona-academic-fr-publications-1",
          fields: {
            title: plain(
              "Effets des sécheresses sur l'exportation d'azote en bassins versants méditerranéens",
            ),
            subtitle: plain("Revue d'hydrologie et de biogéochimie"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("Première autrice. Citée "), b("27 fois"), t(".")),
            ),
          },
        },
        {
          id: "persona-academic-fr-publications-2",
          fields: {
            title: plain(
              "Réseaux de capteurs pour le suivi continu de la qualité de l'eau",
            ),
            subtitle: plain("Environmental Sensing and Methods"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Écrit avec 5 collaborateurs. Voir le "),
                link(
                  "jeu de données ouvert",
                  "https://example.com/data/rivieres",
                ),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-publications-3",
          fields: {
            title: plain(
              "Rétention de l'azote dans les zones humides restaurées",
            ),
            subtitle: plain("Écologie et restauration"),
            startDate: plain("2022"),
            endDate: plain("2022"),
            description: prose(
              p(t("Première autrice. Issu de la thèse de doctorat.")),
            ),
          },
        },
        {
          id: "persona-academic-fr-publications-4",
          fields: {
            title: plain(
              "Flux de phosphore dans les petits cours d'eau agricoles",
            ),
            subtitle: plain("Revue des sciences de l'eau"),
            startDate: plain("2017"),
            endDate: plain("2017"),
            description: prose(
              p(t("Seconde autrice, issu du mémoire de master.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-grants",
      type: "custom",
      title: "Financements et distinctions",
      variant: "list",
      entries: [
        {
          id: "persona-academic-fr-grants-1",
          fields: {
            title: plain("Aide à la jeune chercheuse"),
            subtitle: plain(
              "Agence nationale pour la recherche environnementale",
            ),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(
                b("150 000 €"),
                t(" sur 3 ans pour l'étude des sécheresses et de l'azote."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-grants-2",
          fields: {
            title: plain("Prix de la meilleure communication orale"),
            subtitle: plain("Journées de l'hydrologie française"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(
                t("Choisie parmi "),
                b("120"),
                t(" présentations de doctorants."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-grants-3",
          fields: {
            title: plain("Contrat doctoral"),
            subtitle: plain(
              "École doctorale des sciences de la Terre et de l'environnement",
            ),
            startDate: plain("2018"),
            endDate: plain("2018"),
            description: prose(
              p(t("Financement complet de trois ans pour la thèse.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-organizations",
      type: "organizations",
      title: "Enseignement et service à la communauté",
      entries: [
        {
          id: "persona-academic-fr-organizations-1",
          fields: {
            role: plain("Relectrice pour des revues"),
            organization: plain("Revue d'hydrologie et de biogéochimie"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Évalue "),
                  b("12 manuscrits"),
                  t(
                    " sur la qualité de l'eau et la modélisation de bassins versants.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-fr-organizations-2",
          fields: {
            role: plain("Chargée de travaux dirigés"),
            organization: plain(
              "Université de Garonne-Sud, analyse de données environnementales",
            ),
            startDate: plain("2019"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t("Anime des travaux pratiques sous R pour "),
                  b("60 étudiants"),
                  t(" par an et refond les exercices du cours."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-fr-skills-1",
          fields: { name: plain("R et tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-fr-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-fr-skills-3",
          fields: {
            name: plain("Modélisation statistique"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-fr-skills-4",
          fields: {
            name: plain("Chimie de l'eau et analyses de laboratoire"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-fr-skills-5",
          fields: {
            name: plain("SIG (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-fr-skills-6",
          fields: {
            name: plain("Réseaux de capteurs et instrumentation de terrain"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-fr-skills-7",
          fields: {
            name: plain("Rédaction de projets de recherche"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-fr-skills-8",
          fields: {
            name: plain("Rédaction scientifique"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-fr-skills-9",
          fields: {
            name: plain("Recherche reproductible (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-fr-skills-10",
          fields: {
            name: plain("Encadrement de doctorants"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-academic-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-academic-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-academic-fr-languages-3",
          fields: { name: plain("Espagnol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
