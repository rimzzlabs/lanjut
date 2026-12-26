import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** French persona: Julien Moreau, Data Scientist (Toulouse). */
export const PERSONA_TECHNOLOGY_FR: Resume = {
  id: "persona-technology-fr",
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
      firstName: plain("Julien"),
      lastName: plain("Moreau"),
      jobTitle: plain("Data scientist"),
      email: plain("julien.moreau@example.com"),
      phone: plain("+33612345987"),
      city: plain("Toulouse"),
      province: plain("Haute-Garonne"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-technology-fr-link-github",
        platform: "github",
        url: "github.com/jlefevre",
      },
      {
        id: "persona-technology-fr-link-huggingface",
        platform: "huggingface",
        url: "huggingface.co/jlefevre",
      },
      {
        id: "persona-technology-fr-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/julienmoreau",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-technology-fr-summary-1",
          fields: {
            body: prose(
              p(
                t("Data scientist avec "),
                b("8 ans"),
                t(
                  " d'expérience dans la transformation de données de mobilité et de santé en modèles utilisés en production. Solide en ",
                ),
                b("Python"),
                t(", "),
                b("SQL"),
                t(" et "),
                i("apprentissage automatique"),
                t(
                  ", avec un goût pour les résultats mesurables. À l'aise pour expliquer une méthode à des équipes métier et pour suivre un modèle jusqu'à sa supervision.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-technology-fr-experience-1",
          fields: {
            title: plain("Data scientist senior"),
            company: plain("Garonne Mobilité"),
            location: plain("Toulouse, France"),
            companyContext: plain(
              "Opérateur de transport urbain, 400 000 voyageurs par jour",
            ),
            website: plain("garonne-mobilite.example.com"),
            startDate: plain("Jan 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Conception d'un modèle de prévision de fréquentation qui a réduit les écarts d'offre de ",
                  ),
                  b("15%"),
                  t(" sur "),
                  b("12"),
                  t(" lignes."),
                ),
                li(
                  t(
                    "Mise en place d'un modèle de détection d'anomalies sur les capteurs, avec ",
                  ),
                  b("30%"),
                  t(" de pannes détectées en avance."),
                ),
                li(
                  t(
                    "Passage d'un traitement quotidien à un pipeline en continu, avec un délai de prédiction ramené de 3 heures à ",
                  ),
                  b("5 minutes"),
                  t("."),
                ),
                li(
                  t("Publication du paquet open source "),
                  link(
                    "garonne-flow",
                    "https://github.com/jlefevre/garonne-flow",
                  ),
                  t(", utilisé par "),
                  b("4"),
                  t(" équipes internes."),
                ),
                li(
                  t("Encadrement de "),
                  b("3"),
                  t(
                    " data analysts et rédaction du guide de bonnes pratiques de l'équipe.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-fr-experience-2",
          fields: {
            title: plain("Data scientist"),
            company: plain("Atelier Données SAS"),
            location: plain("Paris, France"),
            companyContext: plain(""),
            website: plain("atelier-donnees.example.com"),
            startDate: plain("Sep 2018"),
            endDate: plain("Dec 2021"),
            description: prose(
              ul(
                li(
                  t("Développement d'un moteur de recommandation pour "),
                  b("1,2 million"),
                  t(" d'utilisateurs, avec "),
                  b("+11%"),
                  t(" de clics en test A/B."),
                ),
                li(
                  t("Industrialisation de "),
                  b("8"),
                  t(
                    " modèles sur un orchestrateur Airflow, avec des mises à jour réduites de 2 semaines à ",
                  ),
                  b("2 jours"),
                  t("."),
                ),
                li(
                  t("Création de tableaux de bord pour "),
                  b("25"),
                  t(" responsables, qui ont remplacé les rapports manuels."),
                ),
                li(
                  t("Rédaction de contrôles de "),
                  i("qualité des données"),
                  t(" qui ont détecté "),
                  b("12"),
                  t(" ruptures de schéma en amont."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-fr-experience-3",
          fields: {
            title: plain("Ingénieur data"),
            company: plain("Hexa Santé"),
            location: plain("Lyon, France"),
            companyContext: plain(""),
            website: plain("hexa-sante.example.com"),
            startDate: plain("Oct 2016"),
            endDate: plain("Aug 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Construction de pipelines SQL et Python pour des données de ",
                  ),
                  b("60"),
                  t(" établissements de santé."),
                ),
                li(
                  t(
                    "Modélisation du risque de réadmission avec une régression logistique, avec un AUC de ",
                  ),
                  b("0,81"),
                  t("."),
                ),
                li(
                  t(
                    "Fusion de trois sources de données avec un taux de rapprochement de ",
                  ),
                  b("96%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-fr-projects",
      type: "projects",
      title: "Projets",
      entries: [
        {
          id: "persona-technology-fr-projects-1",
          fields: {
            title: plain("garonne-flow"),
            company: plain("Créateur et mainteneur"),
            website: plain("github.com/jlefevre/garonne-flow"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Bibliothèque open source de prévision de flux de voyageurs, avec ",
                  ),
                  b("700+"),
                  t(" étoiles sur GitHub."),
                ),
                li(
                  t(
                    "Inclut des tests rétrospectifs, des intervalles de prédiction et une petite interface en ligne de commande.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-fr-projects-2",
          fields: {
            title: plain("Modèle de classification de textes"),
            company: plain("Auteur"),
            website: plain("huggingface.co/jlefevre"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t(
                    "Modèle français de classification de courriels publié sur Hugging Face, avec ",
                  ),
                  b("15 000"),
                  t(" téléchargements par mois."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-technology-fr-education-1",
          fields: {
            institution: plain("École nationale d'ingénieurs de Garonne"),
            degree: plain("Diplôme d'ingénieur, mathématiques appliquées"),
            location: plain("Toulouse, France"),
            startDate: plain("2013"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Spécialisation en apprentissage statistique. Stage de fin d'études sur la prévision de séries temporelles.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-fr-education-2",
          fields: {
            institution: plain("Université de Garonne"),
            degree: plain("Licence de mathématiques"),
            location: plain("Toulouse, France"),
            startDate: plain("2010"),
            endDate: plain("2013"),
            details: prose(
              p(t("Mention bien. Responsable du club de programmation.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-fr-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-technology-fr-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("Programme de certification TensorFlow"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-fr-certifications-2",
          fields: {
            name: plain("Certification Data Engineer professionnel"),
            issuer: plain("Institut Cloud France"),
            url: plain("institut-cloud.example.com/verifier"),
          },
        },
      ],
    },
    {
      id: "persona-technology-fr-publications",
      type: "custom",
      variant: "list",
      title: "Publications et conférences",
      entries: [
        {
          id: "persona-technology-fr-publications-1",
          fields: {
            title: plain(
              "Prévision de fréquentation par apprentissage profond",
            ),
            subtitle: plain("Journées françaises de la science des données"),
            startDate: plain("Oct 2023"),
            endDate: plain("Oct 2023"),
            description: prose(
              p(
                t("Article sur un modèle hybride réduisant l'erreur de "),
                b("17%"),
                t(" par rapport à la référence."),
              ),
            ),
          },
        },
        {
          id: "persona-technology-fr-publications-2",
          fields: {
            title: plain("Mettre un modèle en production"),
            subtitle: plain("Meetup Data Toulouse"),
            startDate: plain("Apr 2022"),
            endDate: plain("Apr 2022"),
            description: prose(
              p(
                t("Conférence devant "),
                b("200"),
                t(" participants sur la supervision et le suivi des dérives."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-fr-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-fr-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-fr-skills-3",
          fields: {
            name: plain("Apprentissage automatique"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-fr-skills-4",
          fields: {
            name: plain("Prévision de séries temporelles"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-fr-skills-5",
          fields: { name: plain("Tests A/B"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-fr-skills-6",
          fields: {
            name: plain("XGBoost et LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-fr-skills-7",
          fields: { name: plain("Airflow et dbt"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-fr-skills-8",
          fields: {
            name: plain("Power BI et Metabase"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-fr-skills-9",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-fr-skills-10",
          fields: { name: plain("MLflow"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-technology-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-technology-fr-languages-3",
          fields: { name: plain("Espagnol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
