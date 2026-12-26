import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** French persona: Thomas Lefèvre, professeur de mathématiques en collège et lycée à Nantes. */
export const PERSONA_EDUCATION_FR: Resume = {
  id: "persona-education-fr",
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
      firstName: plain("Thomas"),
      lastName: plain("Lefèvre"),
      jobTitle: plain("Professeur de mathématiques"),
      email: plain("thomas.lefevre@example.com"),
      phone: plain("+33698765432"),
      city: plain("Nantes"),
      province: plain("Loire-Atlantique"),
      country: plain("France"),
    },
    links: [
      {
        id: "persona-education-fr-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/thomaslefevre",
      },
      {
        id: "persona-education-fr-link-youtube",
        platform: "youtube",
        url: "youtube.com/@maths-avec-thomas",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-fr-summary",
      type: "summary",
      title: "Profil",
      entries: [
        {
          id: "persona-education-fr-summary-1",
          fields: {
            body: prose(
              p(
                t("Professeur certifié de mathématiques avec "),
                b("11 ans"),
                t(
                  " d'expérience en collège et en lycée, de la 6e à la terminale, y compris la spécialité mathématiques et l'option maths expertes. Pédagogie ",
                ),
                i("claire et progressive"),
                t(
                  ", évaluations par compétences et suivi des élèves en difficulté. À l'aise pour animer une équipe disciplinaire, accompagner des stagiaires et produire des ressources numériques.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-experience",
      type: "experience",
      title: "Expérience professionnelle",
      entries: [
        {
          id: "persona-education-fr-experience-1",
          fields: {
            title: plain(
              "Professeur de mathématiques et coordonnateur de discipline",
            ),
            company: plain("Lycée Marcel-Aubrac"),
            location: plain("Nantes, France"),
            companyContext: plain("Lycée général de 1 200 élèves"),
            website: plain("lycee-aubrac.example.com"),
            startDate: plain("Sep 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Enseignement en seconde, première et terminale auprès de ",
                  ),
                  b("170 élèves"),
                  t(" par an, dont deux classes de spécialité mathématiques."),
                ),
                li(
                  t("Coordination d'une équipe de "),
                  b("8 professeurs"),
                  t(
                    " et pilotage des devoirs communs de la seconde à la terminale.",
                  ),
                ),
                li(
                  t(
                    "Hausse du taux de réussite au baccalauréat en spécialité mathématiques de ",
                  ),
                  b("84 %"),
                  t(" à "),
                  b("93 %"),
                  t(" en quatre ans."),
                ),
                li(
                  t(
                    "Création d'un dispositif d'aide aux devoirs en petits groupes, suivi par ",
                  ),
                  b("60 élèves"),
                  t(" chaque année."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-fr-experience-2",
          fields: {
            title: plain("Professeur de mathématiques"),
            company: plain("Collège des Tilleuls"),
            location: plain("Saint-Nazaire, France"),
            companyContext: plain(""),
            website: plain("college-tilleuls.example.com"),
            startDate: plain("Sep 2015"),
            endDate: plain("Aug 2019"),
            description: prose(
              ul(
                li(
                  t(
                    "Enseignement de la 6e à la 3e, avec quatre classes et jusqu'à ",
                  ),
                  b("28 élèves"),
                  t(" par classe."),
                ),
                li(
                  t(
                    "Mise en place de l'évaluation par compétences, adoptée ensuite par ",
                  ),
                  b("6 collègues"),
                  t("."),
                ),
                li(
                  t(
                    "Animation d'un club de logique et de jeux mathématiques pour ",
                  ),
                  b("35 élèves"),
                  t(" volontaires."),
                ),
                li(
                  t("Publication de capsules vidéo sur la chaîne "),
                  link(
                    "Maths avec Thomas",
                    "https://youtube.com/@maths-avec-thomas",
                  ),
                  t(", avec plus de 30 000 vues."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-fr-experience-3",
          fields: {
            title: plain("Professeur stagiaire de mathématiques"),
            company: plain("Collège Pierre-Brosse"),
            location: plain("Angers, France"),
            companyContext: plain(""),
            website: plain("college-brosse.example.com"),
            startDate: plain("Sep 2014"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t(
                    "Année de stage validée avec avis très favorable de l'inspection.",
                  ),
                ),
                li(
                  t("Conception de "),
                  b("12 séquences"),
                  t(
                    " pédagogiques en algèbre et en géométrie pour des classes de 4e et de 3e.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-education",
      type: "education",
      title: "Formation",
      entries: [
        {
          id: "persona-education-fr-education-1",
          fields: {
            institution: plain("Université de Loire-Ouest"),
            degree: plain("Master MEEF Mathématiques"),
            location: plain("Nantes, France"),
            startDate: plain("2012"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Mention bien. Mémoire de recherche sur l'enseignement de la démonstration en classe de 4e.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-fr-education-2",
          fields: {
            institution: plain("Université de Loire-Ouest"),
            degree: plain("Licence de mathématiques"),
            location: plain("Nantes, France"),
            startDate: plain("2009"),
            endDate: plain("2012"),
            details: prose(
              p(
                t(
                  "Mention bien. Parcours analyse et algèbre, avec un stage d'observation de six semaines en collège.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-education-fr-certifications-1",
          fields: {
            name: plain("CAPES de mathématiques"),
            issuer: plain("Ministère de l'Éducation nationale"),
            url: plain("education.example.com/capes"),
          },
        },
        {
          id: "persona-education-fr-certifications-2",
          fields: {
            name: plain("Certification Pix"),
            issuer: plain("Pix"),
            url: plain("pix.example.com/certification"),
          },
        },
        {
          id: "persona-education-fr-certifications-3",
          fields: {
            name: plain("Formation de formateur académique"),
            issuer: plain("Académie de Nantes"),
            url: plain("ac-nantes.example.com/formation"),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-organizations",
      type: "organizations",
      title: "Engagement associatif",
      entries: [
        {
          id: "persona-education-fr-organizations-1",
          fields: {
            role: plain("Entraîneur"),
            organization: plain("Association Maths en Jeu Nantes"),
            startDate: plain("Jan 2018"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Préparation de "),
                  b("24 élèves"),
                  t(
                    " aux rallyes mathématiques, avec trois podiums régionaux.",
                  ),
                ),
                li(
                  t(
                    "Rédaction de problèmes hebdomadaires et organisation de deux stages par an.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-fr-organizations-2",
          fields: {
            role: plain("Bénévole"),
            organization: plain("Aide aux devoirs de quartier, Nantes"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            description: prose(
              ul(
                li(
                  t("Soutien scolaire hebdomadaire pour "),
                  b("10 collégiens"),
                  t(" en mathématiques."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-training",
      type: "custom",
      title: "Formations dispensées",
      variant: "list",
      entries: [
        {
          id: "persona-education-fr-training-1",
          fields: {
            title: plain("Évaluer par compétences en mathématiques"),
            subtitle: plain("Académie de Nantes"),
            startDate: plain("Nov 2023"),
            endDate: plain("Nov 2023"),
            description: prose(
              ul(
                li(
                  t("Journée de formation pour "),
                  b("45 enseignants"),
                  t(" du second degré, notée 4,6 sur 5."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-fr-training-2",
          fields: {
            title: plain("Algorithmique et Python au lycée"),
            subtitle: plain("Réseau de formation du département"),
            startDate: plain("Mar 2021"),
            endDate: plain("Jun 2021"),
            description: prose(
              ul(
                li(
                  t("Quatre ateliers pour "),
                  b("30 professeurs"),
                  t(" sur la programmation en classe de seconde."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-skills",
      type: "skills",
      title: "Compétences",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-fr-skills-1",
          fields: {
            name: plain("Conception de séquences pédagogiques"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-fr-skills-2",
          fields: {
            name: plain(
              "Mathématiques du lycée (spécialité et maths expertes)",
            ),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-fr-skills-3",
          fields: {
            name: plain("Évaluation par compétences"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-fr-skills-4",
          fields: {
            name: plain("Gestion de classe"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-fr-skills-5",
          fields: {
            name: plain("Différenciation pédagogique"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-fr-skills-6",
          fields: {
            name: plain("Accompagnement de stagiaires"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-fr-skills-7",
          fields: {
            name: plain("GeoGebra et Python"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-fr-skills-8",
          fields: {
            name: plain("Tableur (Excel, LibreOffice)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-fr-skills-9",
          fields: {
            name: plain("Production de vidéos pédagogiques"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-fr-skills-10",
          fields: {
            name: plain("Relation avec les familles"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-education-fr-languages",
      type: "languages",
      title: "Langues",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-fr-languages-1",
          fields: { name: plain("Français"), level: plain("Native") },
        },
        {
          id: "persona-education-fr-languages-2",
          fields: { name: plain("Anglais"), level: plain("Professional") },
        },
        {
          id: "persona-education-fr-languages-3",
          fields: { name: plain("Allemand"), level: plain("Basic") },
        },
      ],
    },
  ],
};
