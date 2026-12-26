import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemple de CV : Chloé Marchand, Responsable marketing digital (France). */
export const PERSONA_MARKETING_FR: Resume = {
  id: "persona-marketing-fr",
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
      firstName: plain("Chloé"),
      lastName: plain("Marchand"),
      jobTitle: plain("Responsable marketing digital"),
      email: plain("chloe.marchand@example.com"),
      phone: plain("+33698765432"),
      city: plain("Nantes"),
      province: plain("Loire-Atlantique"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-marketing-fr-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/chloemarchand",
      },
      {
        id: "persona-marketing-fr-link-website",
        platform: "website",
        url: "chloemarchand.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-marketing-fr-summary-1",
          fields: {
            body: prose(
              p(
                t("Responsable marketing digital avec "),
                b("plus de 7 ans"),
                t(
                  " d'expérience en growth, contenu et publicité payante pour des marques e-commerce et SaaS. A piloté jusqu'à ",
                ),
                b("3,5 M€"),
                t(" de budget média par an et construit des "),
                i("parcours d'acquisition complets"),
                t(
                  " qui réduisent le coût par client. Travaille en étroite collaboration avec les équipes commerciales, produit et design.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-marketing-fr-experience-1",
          fields: {
            title: plain("Responsable marketing digital"),
            company: plain("Atelier Loire Numérique"),
            location: plain("Nantes, France"),
            companyContext: plain(
              "Éditeur de logiciels de gestion pour 4 000 PME",
            ),
            website: plain("atelierloire.example.com"),
            startDate: plain("Apr 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Pilotage d'un budget média de "),
                  b("2,2 M€"),
                  t(
                    " par an sur Google Ads, LinkedIn et Meta Ads, avec un coût par lead qualifié en baisse de ",
                  ),
                  b("32 %"),
                  t("."),
                ),
                li(
                  t(
                    "Refonte des scénarios d'e-mailing dans HubSpot, avec un taux de conversion essai-abonnement passé de 8 % à ",
                  ),
                  b("13 %"),
                  t("."),
                ),
                li(
                  t(
                    "Direction d'un plan SEO et contenu de 70 articles, avec une hausse du trafic organique de ",
                  ),
                  b("110 %"),
                  t(" en 16 mois."),
                ),
                li(
                  t(
                    "Mise en place de l'attribution dans Google Analytics 4 et Looker Studio, qui a réorienté ",
                  ),
                  b("450 k€"),
                  t(" vers les canaux les plus rentables."),
                ),
                li(
                  t(
                    "Encadrement de quatre marketeurs et animation d'un point hebdomadaire avec les équipes commerciales.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-fr-experience-2",
          fields: {
            title: plain("Chargée de marketing digital"),
            company: plain("Maison Océane"),
            location: plain("Rennes, France"),
            companyContext: plain(
              "Boutique en ligne de mode avec 22 M€ de chiffre d'affaires",
            ),
            website: plain("maisonoceane.example.com"),
            startDate: plain("Sep 2019"),
            endDate: plain("Mar 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Gestion de campagnes Google Shopping et Meta Ads avec un ROAS global de ",
                  ),
                  b("4,8"),
                  t("."),
                ),
                li(
                  t(
                    "Lancement d'un scénario de relance de panier en 10 e-mails, qui a généré ",
                  ),
                  b("280 k€"),
                  t(" la première année."),
                ),
                li(
                  t("Réalisation de "),
                  b("40"),
                  t(
                    " tests A/B sur les pages produit, avec un taux de conversion passé de 1,9 % à 2,8 %.",
                  ),
                ),
                li(
                  t("Croissance de la base e-mail de 35 000 à "),
                  b("95 000"),
                  t(" abonnés grâce aux jeux-concours."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-fr-experience-3",
          fields: {
            title: plain("Assistante marketing"),
            company: plain("Agence Estuaire"),
            location: plain("Nantes, France"),
            companyContext: plain(""),
            website: plain("agenceestuaire.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2019"),
            description: prose(
              ul(
                li(
                  t("Rédaction et planification de contenus sociaux pour "),
                  b("10"),
                  t(
                    " clients locaux, avec un taux d'engagement moyen de 5,5 %.",
                  ),
                ),
                li(
                  t(
                    "Production de rapports mensuels dans Google Analytics, utilisés par les clients pour arbitrer leurs budgets.",
                  ),
                ),
                li(
                  t("Coordination de 18 événements et webinaires pour "),
                  b("3 000"),
                  t(" inscrits au total."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-fr-projects",
      type: "projects",
      title: "Campagnes",
      entries: [
        {
          id: "persona-marketing-fr-projects-1",
          fields: {
            title: plain("Lancement Printemps Atelier Loire"),
            company: plain("Responsable de campagne"),
            website: plain("atelierloire.example.com/printemps"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              ul(
                li(
                  t(
                    "Pilotage d'un lancement de six semaines sur les canaux payants, e-mail et partenaires, avec ",
                  ),
                  b("380 k€"),
                  t(" de budget."),
                ),
                li(
                  t("Obtention de "),
                  b("1 800"),
                  t(" démonstrations qualifiées, soit "),
                  b("25 %"),
                  t(" de plus que l'objectif."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-fr-projects-2",
          fields: {
            title: plain("Soldes d'été Maison Océane"),
            company: plain("Responsable du canal média payant"),
            website: plain("maisonoceane.example.com/soldes"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Gestion de 150 k€ de budget média pour "),
                  b("1,1 M€"),
                  t(" de ventes en dix jours."),
                ),
                li(
                  t("Partage de la méthode dans une "),
                  link(
                    "étude de cas publique",
                    "https://chloemarchand.example.com/soldes-ete",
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
      id: "persona-marketing-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-marketing-fr-education-1",
          fields: {
            institution: plain("Audencia Business School"),
            degree: plain("Master en marketing et communication digitale"),
            location: plain("Nantes, France"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Diplômée avec "),
                b("mention bien"),
                t(
                  ". Cours suivis : études de marché, analyse de données web et stratégie de marque. Présidente de la junior-entreprise marketing du campus.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-fr-education-2",
          fields: {
            institution: plain("IUT de Nantes"),
            degree: plain("DUT Techniques de commercialisation"),
            location: plain("Nantes, France"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            details: prose(
              p(
                t("Diplômée avec "),
                b("mention assez bien"),
                t(". Stage de dix semaines en communication locale."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-fr-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-marketing-fr-certifications-1",
          fields: {
            name: plain("Google Ads Search Certification"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-fr-certifications-2",
          fields: {
            name: plain("HubSpot Inbound Marketing Certification"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-fr-certifications-3",
          fields: {
            name: plain("Certification Google Analytics"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/ga4"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-fr-skills-1",
          fields: {
            name: plain("Médias payants (Google Ads, Meta Ads, LinkedIn)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-fr-skills-2",
          fields: {
            name: plain("SEO et stratégie de contenu"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-fr-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-fr-skills-4",
          fields: {
            name: plain("HubSpot et e-mailing"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-fr-skills-5",
          fields: {
            name: plain("Tests A/B et optimisation de conversion"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-fr-skills-6",
          fields: {
            name: plain("Budget et prévisions"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-fr-skills-7",
          fields: {
            name: plain("Modèles d'attribution"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-fr-skills-8",
          fields: {
            name: plain("Tableaux de bord Looker Studio"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-fr-skills-9",
          fields: {
            name: plain("Management d'équipe"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-fr-skills-10",
          fields: {
            name: plain("Rédaction publicitaire"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-marketing-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-marketing-fr-languages-3",
          fields: { name: plain("Espagnol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
