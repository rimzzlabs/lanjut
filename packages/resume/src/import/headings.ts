import { A, pipe, S } from "@mobily/ts-belt";
import type { SectionType } from "..";

/**
 * English, Indonesian, French, Spanish, German, and Portuguese heading keywords per recognized section type.
 * Matching is case-insensitive against short lines only; a document that uses
 * these words as a heading is detected, others fall through to `custom` or body.
 */
const HEADING_KEYWORDS: Array<[SectionType, string[]]> = [
  [
    "summary",
    [
      "summary",
      "professional summary",
      "profile",
      "professional profile",
      "objective",
      "career objective",
      "about",
      "about me",
      "ringkasan",
      "profil",
      "tentang",
      "tentang saya",
      "ikhtisar",
      "objektif",
      "synthèse",
      "profil professionnel",
      "à propos",
      "objectif",
      "résumé",
      "resumen",
      "perfil",
      "perfil profesional",
      "sobre mí",
      "objetivo",
      "objetivo profesional",
      "kurzprofil",
      "über mich",
      "zusammenfassung",
      "resumo",
      "resumo profissional",
      "perfil profissional",
      "sobre mim",
      "objetivo profissional",
    ],
  ],
  [
    "experience",
    [
      "experience",
      "work experience",
      "professional experience",
      "employment",
      "employment history",
      "work history",
      "pengalaman",
      "pengalaman kerja",
      "pengalaman profesional",
      "riwayat pekerjaan",
      "expérience",
      "expériences",
      "expérience professionnelle",
      "expériences professionnelles",
      "parcours professionnel",
      "experiencia",
      "experiencia laboral",
      "experiencia profesional",
      "trayectoria profesional",
      "berufserfahrung",
      "berufliche erfahrung",
      "beruflicher werdegang",
      "erfahrung",
      "experiência",
      "experiências",
      "experiência profissional",
      "histórico profissional",
    ],
  ],
  [
    "internship",
    [
      "internship",
      "internships",
      "magang",
      "pengalaman magang",
      "stage",
      "stages",
      "prácticas",
      "prácticas profesionales",
      "pasantías",
      "praktika",
      "praktikum",
      "estágio",
      "estágios",
    ],
  ],
  [
    "projects",
    [
      "projects",
      "project",
      "personal projects",
      "proyek",
      "portofolio",
      "portfolio",
      "projets",
      "projet",
      "projets personnels",
      "proyectos",
      "proyecto",
      "proyectos personales",
      "projekte",
      "projekt",
      "projetos",
      "projeto",
      "projetos pessoais",
    ],
  ],
  [
    "organizations",
    [
      "organizations",
      "organization",
      "organizational experience",
      "activities",
      "volunteer",
      "volunteering",
      "leadership",
      "organisasi",
      "pengalaman organisasi",
      "kegiatan",
      "kepanitiaan",
      "relawan",
      "kepemimpinan",
      "associations",
      "vie associative",
      "engagement associatif",
      "bénévolat",
      "activités",
      "organizaciones",
      "voluntariado",
      "actividades",
      "liderazgo",
      "engagement",
      "ehrenamt",
      "ehrenamtliches engagement",
      "organisationen",
      "organizações",
      "trabalho voluntário",
      "atividades",
      "atividades extracurriculares",
      "liderança",
    ],
  ],
  [
    "education",
    [
      "education",
      "academic background",
      "academics",
      "pendidikan",
      "riwayat pendidikan",
      "latar belakang pendidikan",
      "akademik",
      "formation",
      "formations",
      "parcours académique",
      "études",
      "educación",
      "formación",
      "formación académica",
      "estudios",
      "ausbildung",
      "bildungsweg",
      "studium",
      "formação",
      "formação acadêmica",
      "educação",
      "escolaridade",
    ],
  ],
  [
    "certifications",
    [
      "certifications",
      "certification",
      "certificates",
      "licenses",
      "licenses & certifications",
      "sertifikat",
      "sertifikasi",
      "lisensi",
      "certifications",
      "certificats",
      "certificaciones",
      "certificados",
      "licencias",
      "zertifikate",
      "zertifizierungen",
      "weiterbildung",
      "certificações",
    ],
  ],
  [
    "skills",
    [
      "skills",
      "technical skills",
      "expertise",
      "competencies",
      "core competencies",
      "keahlian",
      "keterampilan",
      "kemampuan",
      "kompetensi",
      "compétences",
      "compétences techniques",
      "habilidades",
      "habilidades técnicas",
      "competencias",
      "aptitudes",
      "conocimientos",
      "kenntnisse",
      "fähigkeiten",
      "kompetenzen",
      "it-kenntnisse",
      "competências",
      "conhecimentos",
    ],
  ],
  [
    "languages",
    [
      "languages",
      "language",
      "bahasa",
      "kemampuan bahasa",
      "langues",
      "idiomas",
      "sprachen",
      "sprachkenntnisse",
      "línguas",
    ],
  ],
];

export interface HeadingMatch {
  type: SectionType;
  /** The heading text as it should appear (used as the title of a custom section). */
  title: string;
  /** The line only contains a heading word, as "Bahasa Jepang" contains "bahasa". */
  partial?: true;
}

function normalizeHeading(line: string): string {
  return pipe(
    line,
    S.trim,
    S.toLowerCase,
    S.replaceByRe(/[\s:•·.\-–—|]+$/g, ""),
    S.trim,
  );
}

/**
 * An all-caps line that reads like a heading rather than a stray acronym.
 * Requires two or more words, or a single word of at least six letters, so
 * short acronyms in body text (AWS, IAAP, IEEE) are not mistaken for headings.
 */
function looksLikeAllCapsHeading(line: string): boolean {
  const letters = S.replaceByRe(line, /[^a-zA-Z]/g, "");
  if (S.length(letters) < 2 || letters !== S.toUpperCase(letters)) {
    return false;
  }
  return (
    pipe(line, S.trim, S.splitByRe(/\s+/), A.length) >= 2 ||
    S.length(letters) >= 6
  );
}

function toTitleCase(line: string): string {
  return line
    .toLowerCase()
    .replace(/\b[a-z]/g, (c) => c.toUpperCase())
    .trim();
}

/**
 * Classify a line as a section heading. Returns the recognized section type, or
 * `custom` (with a tidy title) for a heading-like line not in the dictionary, or
 * null for a body line. Deliberately conservative: only short lines qualify, and
 * an unrecognized heading must be all-caps so ordinary title-case body lines are
 * not mistaken for headings.
 */
export function detectHeading(line: string): HeadingMatch | null {
  const trimmed = S.trim(line);
  if (S.isEmpty(trimmed)) return null;
  if (pipe(trimmed, S.splitByRe(/\s+/), A.length) > 5) return null;
  const norm = normalizeHeading(trimmed);
  if (S.isEmpty(norm)) return null;

  for (const [type, keywords] of HEADING_KEYWORDS) {
    if (A.includes(keywords, norm)) return { type, title: trimmed };
  }
  for (const [type, keywords] of HEADING_KEYWORDS) {
    if (A.some(keywords, (keyword) => S.includes(norm, keyword))) {
      return { type, title: trimmed, partial: true };
    }
  }
  if (looksLikeAllCapsHeading(trimmed)) {
    return { type: "custom", title: toTitleCase(trimmed) };
  }
  return null;
}
