import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Résumé d'exemple : Léa Fontaine, infirmière en réanimation (Nantes, France). */
export const PERSONA_HEALTHCARE_FR: Resume = {
  id: "persona-healthcare-fr",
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
      firstName: plain("Léa"),
      lastName: plain("Fontaine"),
      jobTitle: plain("Infirmière en réanimation"),
      email: plain("lea.fontaine@example.com"),
      phone: plain("+33612345678"),
      city: plain("Nantes"),
      province: plain("Loire-Atlantique"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-healthcare-fr-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/leafontaineide",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-healthcare-fr-summary-1",
          fields: {
            body: prose(
              p(
                t("Infirmière diplômée d'État avec "),
                b("plus de 7 ans"),
                t(
                  " d'expérience en réanimation médicale et en surveillance continue. Rigoureuse dans la gestion de la ventilation, des drogues vasoactives et des urgences vitales, avec le souci constant de la ",
                ),
                i("sécurité du patient"),
                t(
                  ". Habituée au travail en équipe pluridisciplinaire et à l'encadrement des étudiants.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-healthcare-fr-experience-1",
          fields: {
            title: plain("Infirmière référente, réanimation médicale"),
            company: plain("Centre hospitalier de la Loire Atlantique"),
            location: plain("Nantes, France"),
            companyContext: plain(
              "Centre hospitalier universitaire de 1\u00a0200 lits",
            ),
            website: plain("chla.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Coordination d'une équipe de "),
                  b("10 infirmiers et aides-soignants"),
                  t(" dans un service de 18 lits."),
                ),
                li(
                  t(
                    "Pilotage d'un protocole de prévention des infections sur cathéter, avec une baisse des incidents de ",
                  ),
                  b("33\u00a0%"),
                  t(" en un an."),
                ),
                li(
                  t(
                    "Prise en charge de patients sous ventilation invasive et sous dialyse continue, avec un taux de sevrage ventilatoire réussi de ",
                  ),
                  b("85\u00a0%"),
                  t("."),
                ),
                li(
                  t("Tutorat de "),
                  b("12 étudiants"),
                  t(" en soins infirmiers, tous validés en stage."),
                ),
                li(
                  t("Animation de formations aux gestes d'urgence pour "),
                  b("90 professionnels"),
                  t(" de l'établissement."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-fr-experience-2",
          fields: {
            title: plain("Infirmière, service d'accueil des urgences"),
            company: plain("Hôpital Saint-Aubin"),
            location: plain("Angers, France"),
            companyContext: plain("Hôpital général de 650 lits"),
            website: plain("hopital-saintaubin.example.com"),
            startDate: plain("Sep 2019"),
            endDate: plain("Feb 2022"),
            description: prose(
              ul(
                li(
                  t("Accueil et tri de "),
                  b("150 patients"),
                  t(" par jour avec l'échelle de tri infirmière du service."),
                ),
                li(
                  t(
                    "Renfort de l'unité de soins critiques pendant la crise sanitaire, avec jusqu'à ",
                  ),
                  b("6 patients"),
                  t(" sous oxygène à haut débit par garde."),
                ),
                li(
                  t(
                    "Refonte de la fiche de transmission vers la réanimation, qui réduit le délai de transfert de ",
                  ),
                  b("20 minutes"),
                  t("."),
                ),
                li(
                  t(
                    "Traçabilité complète des soins dans le dossier patient informatisé, avec ",
                  ),
                  b("97\u00a0%"),
                  t(" de conformité à l'audit interne."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-fr-experience-3",
          fields: {
            title: plain("Infirmière, chirurgie digestive"),
            company: plain("Clinique du Parc"),
            location: plain("Rennes, France"),
            companyContext: plain("Clinique privée de 240 lits"),
            website: plain("cliniqueduparc.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2019"),
            description: prose(
              ul(
                li(
                  t("Suivi de "),
                  b("12 patients"),
                  t(
                    " opérés par garde, avec gestion de la douleur et des drains.",
                  ),
                ),
                li(
                  t(
                    "Mise en place d'un tour de mobilisation précoce qui réduit les chutes de ",
                  ),
                  b("25\u00a0%"),
                  t("."),
                ),
                li(
                  t(
                    "Éducation des patients et des proches avant la sortie, avec une baisse des réhospitalisations à 30 jours de ",
                  ),
                  b("10\u00a0%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-internship",
      type: "internship",
      title: "Stages cliniques",
      entries: [
        {
          id: "persona-healthcare-fr-internship-1",
          fields: {
            title: plain("Étudiante en soins infirmiers, stage en réanimation"),
            company: plain("Centre hospitalier de la Loire Atlantique"),
            location: plain("Nantes, France"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Mar 2017"),
            endDate: plain("May 2017"),
            description: prose(
              ul(
                li(
                  t("Stage de "),
                  b("10 semaines"),
                  t(
                    " auprès de patients opérés du cœur, sous la responsabilité d'une tutrice.",
                  ),
                ),
                li(
                  t(
                    "Présentation d'une étude de cas sur la prévention du délirium, reprise dans le livret d'accueil du service.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-fr-internship-2",
          fields: {
            title: plain("Étudiante en soins infirmiers, stage aux urgences"),
            company: plain("Hôpital Saint-Aubin"),
            location: plain("Angers, France"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Oct 2016"),
            description: prose(
              ul(
                li(
                  t("Pratique du tri et des soins de plaies pendant "),
                  b("5 semaines"),
                  t(" de stage encadré."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-organizations",
      type: "organizations",
      title: "Engagement associatif",
      entries: [
        {
          id: "persona-healthcare-fr-organizations-1",
          fields: {
            role: plain("Bénévole infirmière"),
            organization: plain("Croix-Rouge, antenne de Nantes"),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Participation aux dispositifs de secours lors de "),
                  b("15 événements"),
                  t(" publics par an."),
                ),
                li(
                  t(
                    "Dépistage de la tension et de la glycémie lors de maraudes de santé.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-fr-organizations-2",
          fields: {
            role: plain("Formatrice aux premiers secours"),
            organization: plain("Association Gestes qui sauvent"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Formation de plus de "),
                  b("500 habitants"),
                  t(" au massage cardiaque et à l'usage du défibrillateur."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-healthcare-fr-education-1",
          fields: {
            institution: plain("Université de l'Ouest Atlantique"),
            degree: plain(
              "Diplôme universitaire de soins intensifs et réanimation",
            ),
            location: plain("Nantes, France"),
            startDate: plain("2020"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Formation en cours du soir suivie en parallèle de l'activité. Voir le ",
                ),
                link(
                  "programme",
                  "https://univ-ouest.example.com/du-reanimation",
                ),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-fr-education-2",
          fields: {
            institution: plain(
              "Institut de formation en soins infirmiers de Nantes",
            ),
            degree: plain("Diplôme d'État d'infirmier"),
            location: plain("Nantes, France"),
            startDate: plain("2014"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Formation de trois ans avec 2\u00a0100 heures de stage. Mention bien au travail de fin d'études sur la douleur postopératoire.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-healthcare-fr-certifications-1",
          fields: {
            name: plain("Diplôme d'État d'infirmier, inscription à l'Ordre"),
            issuer: plain("Ordre national des infirmiers"),
            url: plain("ordre-infirmiers.example.fr/verification"),
          },
        },
        {
          id: "persona-healthcare-fr-certifications-2",
          fields: {
            name: plain(
              "Attestation de formation aux gestes et soins d'urgence (AFGSU 2)",
            ),
            issuer: plain("Centre d'enseignement des soins d'urgence"),
            url: plain("cesu.example.fr/afgsu"),
          },
        },
        {
          id: "persona-healthcare-fr-certifications-3",
          fields: {
            name: plain("Advanced Cardiac Life Support (ACLS)"),
            issuer: plain("Société française de médecine d'urgence"),
            url: plain("sfmu.example.fr/acls"),
          },
        },
        {
          id: "persona-healthcare-fr-certifications-4",
          fields: {
            name: plain("Basic Life Support (BLS)"),
            issuer: plain("Société française de médecine d'urgence"),
            url: plain("sfmu.example.fr/bls"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-fr-skills-1",
          fields: {
            name: plain("Ventilation invasive et non invasive"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-2",
          fields: {
            name: plain("Surveillance hémodynamique"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-3",
          fields: {
            name: plain("Drogues vasoactives et sédation"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-4",
          fields: {
            name: plain("Épuration extrarénale continue"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-5",
          fields: {
            name: plain("Urgences vitales et réanimation cardiaque"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-6",
          fields: {
            name: plain("Dossier patient informatisé"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-7",
          fields: {
            name: plain("Éducation du patient et des proches"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-8",
          fields: {
            name: plain("Tutorat des étudiants"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-9",
          fields: {
            name: plain("Hygiène et prévention des infections"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-fr-skills-10",
          fields: {
            name: plain("Organisation des soins"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-healthcare-fr-languages-3",
          fields: { name: plain("Espagnol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
