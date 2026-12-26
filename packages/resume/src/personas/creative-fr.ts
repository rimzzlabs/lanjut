import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemple créatif en français : Manon Delorme, Directrice artistique et designer de marque à Lyon. */
export const PERSONA_CREATIVE_FR: Resume = {
  id: "persona-creative-fr",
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
      firstName: plain("Manon"),
      lastName: plain("Delorme"),
      jobTitle: plain("Directrice artistique, identité de marque"),
      email: plain("manon.delorme@example.com"),
      phone: plain("+33478550136"),
      city: plain("Lyon"),
      province: plain("Auvergne-Rhône-Alpes"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-creative-fr-link-behance",
        platform: "behance",
        url: "behance.net/manondelorme",
      },
      {
        id: "persona-creative-fr-link-website",
        platform: "website",
        url: "manondelorme.example.com",
      },
      {
        id: "persona-creative-fr-link-instagram",
        platform: "instagram",
        url: "instagram.com/manon.delorme.studio",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-creative-fr-summary-1",
          fields: {
            body: prose(
              p(
                t(
                  "Directrice artistique spécialisée en identité de marque, forte de ",
                ),
                b("9 ans"),
                t(
                  " d'expérience en identités visuelles, systèmes éditoriaux et campagnes de lancement pour des marques culturelles et grand public. Transforme un brief flou en ",
                ),
                i("langage visuel cohérent"),
                t(
                  " que les équipes appliquent en autonomie. Solide en typographie, direction artistique et animation d'ateliers de stratégie.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-creative-fr-experience-1",
          fields: {
            title: plain("Directrice artistique senior"),
            company: plain("Atelier Rhône Créatif"),
            location: plain("Lyon"),
            companyContext: plain(
              "Studio de branding indépendant de 18 designers et stratèges",
            ),
            website: plain("atelierrhone.example.com"),
            startDate: plain("Jan 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Pilote des projets d'identité, de la phase de découverte à la charte graphique, pour ",
                  ),
                  b("12 clients"),
                  t(" par an, des start-ups gourmandes aux musées régionaux."),
                ),
                li(
                  t(
                    "Refonte du modèle de charte du studio : délai de livraison réduit de ",
                  ),
                  b("35 %"),
                  t(" et passage de quatre à deux cycles de retouches."),
                ),
                li(
                  t(
                    "Direction artistique d'une campagne saisonnière pour une marque de boissons : ",
                  ),
                  b("2,2 millions"),
                  t(" de personnes touchées et "),
                  b("+17 %"),
                  t(" de ventes en rayon."),
                ),
                li(
                  t(
                    "Anime des ateliers de nommage et de positionnement avec les fondateurs, puis rédige la stratégie.",
                  ),
                ),
                li(
                  t(
                    "Accompagne trois designers juniors et relit chaque choix typographique avant présentation.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-fr-experience-2",
          fields: {
            title: plain("Designer de marque"),
            company: plain("Agence Fourvière"),
            location: plain("Lyon"),
            companyContext: plain(""),
            website: plain("agencefourviere.example.com"),
            startDate: plain("Sep 2018"),
            endDate: plain("Dec 2020"),
            description: prose(
              ul(
                li(
                  t("Conception de systèmes visuels pour plus de "),
                  b("20"),
                  t(
                    " marques de commerce et d'hôtellerie : logos, packaging et signalétique.",
                  ),
                ),
                li(
                  t(
                    "Création d'un packaging modulaire pour une marque de thé, avec ",
                  ),
                  b("20 %"),
                  t(" de coûts d'impression en moins sur "),
                  b("14 références"),
                  t("."),
                ),
                li(
                  t(
                    "Collaboration avec les rédacteurs sur les chartes de ton utilisées par les équipes commerciales.",
                  ),
                ),
                li(
                  t("Gain de "),
                  b("7 compétitions sur 10"),
                  t(" présentées la dernière année."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-fr-experience-3",
          fields: {
            title: plain("Graphiste junior"),
            company: plain("Éditions Les Quais"),
            location: plain("Grenoble"),
            companyContext: plain(""),
            website: plain("lesquais.example.com"),
            startDate: plain("Sep 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Mise en page de livres, d'affiches et d'une revue trimestrielle sous InDesign pour un éditeur indépendant.",
                  ),
                ),
                li(
                  t("Préparation des fichiers d'impression de plus de "),
                  b("50"),
                  t(" titres, sans aucune erreur de tirage."),
                ),
                li(
                  t(
                    "Refonte de la grille de la revue : abonnements en hausse de ",
                  ),
                  b("11 %"),
                  t(" dès la première année."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-creative-fr-education-1",
          fields: {
            institution: plain("École supérieure d'art et de design de Lyon"),
            degree: plain("Master en design graphique"),
            location: plain("Lyon"),
            startDate: plain("2011"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Mention très bien. Mémoire sur "),
                i("la signalétique des petits musées"),
                t(". Monitrice de l'atelier de typographie."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-fr-education-2",
          fields: {
            institution: plain("Atelier de typographie de Villeurbanne"),
            degree: plain("Certificat de typographie avancée"),
            location: plain("Villeurbanne"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Formation à temps partiel : dessin de caractères, lettrage et polices variables.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-fr-projects",
      type: "projects",
      title: "Projets",
      entries: [
        {
          id: "persona-creative-fr-projects-1",
          fields: {
            title: plain("Refonte de Café des Pentes"),
            company: plain("Directrice artistique"),
            website: plain("manondelorme.example.com/cafe-des-pentes"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Nouvelle identité, nouveau packaging et "),
                  b("6"),
                  t(" espaces de vente pour un torréfacteur régional."),
                ),
                li(
                  t("Fréquentation en boutique en hausse de "),
                  b("26 %"),
                  t(" le trimestre suivant."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-fr-projects-2",
          fields: {
            title: plain("Série d'affiches Portes ouvertes"),
            company: plain("Direction artistique"),
            website: plain("manondelorme.example.com/portes-ouvertes"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Direction d'une série annuelle d'affiches pour un collectif de ",
                  ),
                  b("40 ateliers"),
                  t(", imprimée en deux encres."),
                ),
                li(
                  t("Série complète sur "),
                  link(
                    "manondelorme.example.com",
                    "https://manondelorme.example.com/portes-ouvertes",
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
      id: "persona-creative-fr-awards",
      type: "custom",
      variant: "list",
      title: "Distinctions",
      entries: [
        {
          id: "persona-creative-fr-awards-1",
          fields: {
            title: plain("Médaille d'or, design d'emballage"),
            subtitle: plain("Trophées du design Rhône-Alpes"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Pour l'identité Café des Pentes, parmi "),
                b("290"),
                t(" candidatures."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-fr-awards-2",
          fields: {
            title: plain("Jeune talent de l'année"),
            subtitle: plain("Guilde des créatifs lyonnais"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(
              p(
                t(
                  "Décerné pour la gamme de packaging de thé de l'Agence Fourvière.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-fr-skills-1",
          fields: { name: plain("Identité de marque"), level: plain("Expert") },
        },
        {
          id: "persona-creative-fr-skills-2",
          fields: { name: plain("Typographie"), level: plain("Expert") },
        },
        {
          id: "persona-creative-fr-skills-3",
          fields: {
            name: plain("Direction artistique"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-fr-skills-4",
          fields: { name: plain("Packaging"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-fr-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-fr-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-fr-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-fr-skills-8",
          fields: {
            name: plain("Bases du motion (After Effects)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-fr-skills-9",
          fields: {
            name: plain("Animation d'ateliers"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-fr-skills-10",
          fields: {
            name: plain("Collaboration avec les rédacteurs"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-creative-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-creative-fr-languages-3",
          fields: { name: plain("Italien"), level: plain("Basic") },
        },
      ],
    },
  ],
};
