import type { ResumeLanguage, Section, SectionType } from "./types";

export const RESUME_LANGUAGES: ResumeLanguage[] = [
  "en",
  "id",
  "fr",
  "es",
  "de",
  "pt",
  "zh",
];

interface DocumentLabels {
  summary: string;
  experience: string;
  internship: string;
  projects: string;
  organizations: string;
  education: string;
  certificates: string;
  skills: string;
  languages: string;
  /** End-date label for an ongoing role or study. */
  present: string;
  /** Twelve month abbreviations, indexed 0 (January) to 11 (December). */
  months: string[];
  /**
   * Prints the year before the month, with this text after the year and no
   * space: Chinese writes "2019年8月" and a year alone as "2019年".
   */
  yearFirst?: string;
  /** Prints the last (family) name before the first, with no space: "林晓雯". */
  familyNameFirst?: true;
}

/**
 * Fixed labels rendered into the résumé document, per language. Kept separate
 * from the next-intl UI messages: the document's language is its own field, not
 * the app's UI locale.
 */
export const RESUME_LABELS: Record<ResumeLanguage, DocumentLabels> = {
  en: {
    summary: "Summary",
    experience: "Experience",
    internship: "Internship",
    projects: "Projects",
    organizations: "Organizations",
    education: "Education",
    certificates: "Certificates",
    skills: "Skills",
    languages: "Languages",
    present: "Present",
    months: [
      "Jan",
      "Feb",
      "Mar",
      "Apr",
      "May",
      "Jun",
      "Jul",
      "Aug",
      "Sep",
      "Oct",
      "Nov",
      "Dec",
    ],
  },
  id: {
    summary: "Ringkasan",
    experience: "Pengalaman",
    internship: "Magang",
    projects: "Proyek",
    organizations: "Organisasi",
    education: "Pendidikan",
    certificates: "Sertifikat",
    skills: "Keahlian",
    languages: "Bahasa",
    present: "Sekarang",
    months: [
      "Jan",
      "Feb",
      "Mar",
      "Apr",
      "Mei",
      "Jun",
      "Jul",
      "Agu",
      "Sep",
      "Okt",
      "Nov",
      "Des",
    ],
  },
  fr: {
    summary: "Synthèse",
    experience: "Expérience",
    internship: "Stage",
    projects: "Projets",
    organizations: "Associations",
    education: "Formation",
    certificates: "Certifications",
    skills: "Compétences",
    languages: "Langues",
    present: "Présent",
    months: [
      "Janv",
      "Févr",
      "Mars",
      "Avr",
      "Mai",
      "Juin",
      "Juil",
      "Août",
      "Sept",
      "Oct",
      "Nov",
      "Déc",
    ],
  },
  es: {
    summary: "Resumen",
    experience: "Experiencia",
    internship: "Prácticas",
    projects: "Proyectos",
    organizations: "Organizaciones",
    education: "Educación",
    certificates: "Certificaciones",
    skills: "Habilidades",
    languages: "Idiomas",
    present: "Actualidad",
    months: [
      "Ene",
      "Feb",
      "Mar",
      "Abr",
      "May",
      "Jun",
      "Jul",
      "Ago",
      "Sept",
      "Oct",
      "Nov",
      "Dic",
    ],
  },
  de: {
    summary: "Profil",
    experience: "Berufserfahrung",
    internship: "Praktika",
    projects: "Projekte",
    organizations: "Engagement",
    education: "Ausbildung",
    certificates: "Zertifikate",
    skills: "Kenntnisse",
    languages: "Sprachen",
    present: "heute",
    months: [
      "Jan",
      "Feb",
      "März",
      "Apr",
      "Mai",
      "Juni",
      "Juli",
      "Aug",
      "Sept",
      "Okt",
      "Nov",
      "Dez",
    ],
  },
  pt: {
    summary: "Resumo",
    experience: "Experiência",
    internship: "Estágios",
    projects: "Projetos",
    organizations: "Organizações",
    education: "Formação",
    certificates: "Certificações",
    skills: "Habilidades",
    languages: "Idiomas",
    present: "Atual",
    months: [
      "Jan",
      "Fev",
      "Mar",
      "Abr",
      "Mai",
      "Jun",
      "Jul",
      "Ago",
      "Set",
      "Out",
      "Nov",
      "Dez",
    ],
  },
  zh: {
    summary: "个人简介",
    experience: "工作经历",
    internship: "实习经历",
    projects: "项目经历",
    organizations: "社团经历",
    education: "教育背景",
    certificates: "证书",
    skills: "技能",
    languages: "语言能力",
    present: "至今",
    months: [
      "1月",
      "2月",
      "3月",
      "4月",
      "5月",
      "6月",
      "7月",
      "8月",
      "9月",
      "10月",
      "11月",
      "12月",
    ],
    yearFirst: "年",
    familyNameFirst: true,
  },
};

export type CoreSectionType = Exclude<SectionType, "custom">;

/** The headings of the core sections. The résumé's language alone sets them. */
export function coreHeadings(
  language: ResumeLanguage,
): Record<CoreSectionType, string> {
  const labels = RESUME_LABELS[language];
  return {
    summary: labels.summary,
    experience: labels.experience,
    internship: labels.internship,
    projects: labels.projects,
    organizations: labels.organizations,
    education: labels.education,
    certifications: labels.certificates,
    skills: labels.skills,
    languages: labels.languages,
  };
}

/**
 * The heading of a section, on the page and in every text. Only a custom
 * section has a title of its own. The stored title of a core section can hold
 * an old name, and nothing reads it.
 */
export function sectionHeading(
  section: Pick<Section, "type" | "title">,
  language: ResumeLanguage,
): string {
  if (section.type === "custom") return section.title;
  return coreHeadings(language)[section.type];
}
