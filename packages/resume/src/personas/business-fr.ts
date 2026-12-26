import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** L'exemple métier en français : Mathieu Delacroix, analyste financier à Lyon. */
export const PERSONA_BUSINESS_FR: Resume = {
  id: "persona-business-fr",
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
      firstName: plain("Mathieu"),
      lastName: plain("Delacroix"),
      jobTitle: plain("Analyste financier senior"),
      email: plain("mathieu.delacroix@example.com"),
      phone: plain("+33612345678"),
      city: plain("Lyon"),
      province: plain("Auvergne-Rhône-Alpes"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-business-fr-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/mathieudelacroix",
      },
      {
        id: "persona-business-fr-link-website",
        platform: "website",
        url: "mathieudelacroix.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-business-fr-summary-1",
          fields: {
            body: prose(
              p(
                t("Analyste financier avec "),
                b("9 ans"),
                t(
                  " d'expérience en contrôle de gestion et en finance d'entreprise dans l'agroalimentaire et le transport. Construit des ",
                ),
                i("budgets"),
                t(
                  ", des prévisions et des tableaux de bord de direction qui éclairent les décisions. A piloté la planification d'une activité de ",
                ),
                b("380 M€"),
                t(
                  " de chiffre d'affaires et réduit le cycle de prévision mensuel de 9 à 4 jours. Titulaire du CFA, à l'aise avec Excel, SQL et Power BI.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-business-fr-experience-1",
          fields: {
            title: plain("Analyste financier senior, contrôle de gestion"),
            company: plain("Groupe Vallée Agro"),
            location: plain("Lyon, France"),
            companyContext: plain(
              "Fabricant de produits alimentaires avec 380 M€ de chiffre d'affaires",
            ),
            website: plain("valleeagro.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Pilote le budget annuel et le "),
                  b("plan à 3 ans"),
                  t(" de la division snacking, soit "),
                  b("380 M€"),
                  t(" de chiffre d'affaires et 14 centres de coûts."),
                ),
                li(
                  t(
                    "Refonte des prévisions glissantes en modèle par moteurs de coûts, avec une précision passée de 88 % à ",
                  ),
                  b("96 %"),
                  t(" en deux trimestres."),
                ),
                li(
                  t("Identifie "),
                  b("5,9 M€"),
                  t(
                    " d'économies sur les budgets promotionnels grâce à l'analyse du retour sur investissement, reprise par les équipes ventes et marketing.",
                  ),
                ),
                li(
                  t("Réduit le cycle de prévision mensuel de 9 à "),
                  b("4 jours"),
                  t(
                    " en automatisant la collecte des données avec SQL et Power BI.",
                  ),
                ),
                li(
                  t(
                    "Présente les résultats trimestriels à la direction financière et au conseil, et encadre deux analystes juniors.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-fr-experience-2",
          fields: {
            title: plain("Analyste financier"),
            company: plain("Transports Montclair"),
            location: plain("Saint-Étienne, France"),
            companyContext: plain(
              "Transporteur routier régional de 1 200 camions",
            ),
            website: plain("montclair.example.com"),
            startDate: plain("Aug 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("Modélise la rentabilité de "),
                  b("220"),
                  t(
                    " lignes et révise les tarifs des 30 moins rentables, pour ",
                  ),
                  b("2,7 M€"),
                  t(" de marge supplémentaire."),
                ),
                li(
                  t(
                    "Construit le plan d'investissement d'un renouvellement de flotte de ",
                  ),
                  b("40 M€"),
                  t(
                    ", avec des scénarios de location et d'achat validés par la direction financière.",
                  ),
                ),
                li(
                  t(
                    "Ramène l'écart entre budget et réalisé sur le carburant de 11 % à ",
                  ),
                  b("4 %"),
                  t(" grâce à un tableau de bord hebdomadaire."),
                ),
                li(
                  t("Appuie l'"),
                  link(
                    "étude sur l'électrification de la flotte",
                    "https://example.com/montclair-ev",
                  ),
                  t(" avec un modèle de coût total de possession."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-fr-experience-3",
          fields: {
            title: plain("Comptable"),
            company: plain("Cabinet Arvel Conseil"),
            location: plain("Paris, France"),
            companyContext: plain(""),
            website: plain("arvel.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("Clôture chaque mois les comptes de "),
                  b("12"),
                  t(
                    " sociétés d'un portefeuille et rapproche les soldes intragroupe à zéro.",
                  ),
                ),
                li(
                  t("Automatise le classeur de consolidation, soit "),
                  b("15 heures"),
                  t(" gagnées à chaque clôture."),
                ),
                li(
                  t(
                    "Participe à deux audits externes sans constat significatif.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-fr-internship",
      type: "internship",
      title: "Stages",
      entries: [
        {
          id: "persona-business-fr-internship-1",
          fields: {
            title: plain("Stagiaire en finance"),
            company: plain("Banque Rochefort"),
            location: plain("Grenoble, France"),
            companyContext: plain("Banque de détail régionale"),
            website: plain("banquerochefort.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Analyse "),
                  b("1 500"),
                  t(
                    " dossiers de crédit aux petites entreprises et signale 40 dossiers aux clauses incomplètes.",
                  ),
                ),
                li(
                  t("Élabore une prévision des dépôts sur "),
                  b("12 mois"),
                  t(" que l'agence utilise pour sa gestion de trésorerie."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-business-fr-education-1",
          fields: {
            institution: plain("École de Commerce de Villeurs"),
            degree: plain("Master 2 Finance d'entreprise (alternance)"),
            location: plain("Lyon, France"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Mention bien. Enseignements : évaluation d'entreprise, structure du capital et modélisation financière. Finaliste du concours national d'études de cas.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-fr-education-2",
          fields: {
            institution: plain("Université Rhône-Alpes Lumière"),
            degree: plain("Licence Économie et gestion"),
            location: plain("Lyon, France"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Mention bien. Trésorier du club d'investissement, qui gérait un portefeuille étudiant de ",
                ),
                b("60 k€"),
                t("."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-fr-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-business-fr-certifications-1",
          fields: {
            name: plain("Chartered Financial Analyst (CFA)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-fr-certifications-2",
          fields: {
            name: plain("Financial Modeling & Valuation Analyst (FMVA)"),
            issuer: plain("Corporate Finance Institute"),
            url: plain("corporatefinanceinstitute.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-fr-skills-1",
          fields: {
            name: plain("Modélisation financière"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-fr-skills-2",
          fields: {
            name: plain("Budget et prévisions"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-fr-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-fr-skills-4",
          fields: {
            name: plain("Analyse des écarts"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-business-fr-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-fr-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-fr-skills-7",
          fields: {
            name: plain("SAP et Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-fr-skills-8",
          fields: {
            name: plain("Évaluation (DCF, comparables)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-business-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-business-fr-languages-3",
          fields: { name: plain("Italien"), level: plain("Basic") },
        },
      ],
    },
  ],
};
