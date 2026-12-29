import { A, pipe, S } from "@mobily/ts-belt";
import type { SectionType } from "..";

/**
 * English, Indonesian, French, Spanish, German, Portuguese, and Chinese heading keywords per recognized section type.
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
      "个人简介",
      "个人总结",
      "自我评价",
      "简介",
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
      "工作经历",
      "工作经验",
      "职业经历",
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
      "实习经历",
      "实习经验",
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
      "项目经历",
      "项目经验",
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
      "社团经历",
      "校园经历",
      "志愿者经历",
      "社会实践",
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
      "教育背景",
      "教育经历",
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
      "证书",
      "资格证书",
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
      "技能",
      "专业技能",
      "技能特长",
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
      "语言能力",
      "外语能力",
    ],
  ],
];

/**
 * Headings that match only as the whole line. Their words also appear in
 * ordinary lines ("Paid Social Campaigns"), so a part match would split a
 * section. A custom one names a section the dictionary has no type for, in a
 * script with no capitals to mark it, or with a word of another type in it.
 */
const EXACT_HEADINGS: ReadonlyArray<
  readonly [SectionType, ReadonlyArray<string>]
> = [
  [
    "projects",
    [
      "selected work",
      "karya pilihan",
      "campaigns",
      "kampanye",
      "campagnes",
      "campañas",
      "kampagnen",
      "campanhas",
    ],
  ],
  [
    "organizations",
    [
      "teaching and service",
      "pengajaran dan pengabdian",
      "docencia y servicio",
      "enseignement et service à la communauté",
    ],
  ],
  [
    "internship",
    ["clinical placements", "clinical placement", "praktik klinik"],
  ],
  [
    "custom",
    [
      "formación impartida",
      "formations dispensées",
      "发表论文",
      "论文与演讲",
      "获奖经历",
      "基金与奖项",
      "培训与讲座",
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

/**
 * A short line in the font and size of the document's known headings, in any
 * case, as a template prints "Publications and Talks". A sentence ends in
 * punctuation and is not one.
 */
function looksLikeStyledHeading(line: string): boolean {
  return /\p{L}/u.test(line) && !/[.,;:!?]$/.test(line);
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
 * an unrecognized heading must be all-caps, or set like the known headings
 * (`styledAsHeading`), so ordinary title-case body lines are not mistaken for
 * headings.
 */
export function detectHeading(
  line: string,
  styledAsHeading = false,
): HeadingMatch | null {
  const trimmed = S.trim(line);
  if (S.isEmpty(trimmed)) return null;
  const norm = normalizeHeading(trimmed);
  if (S.isEmpty(norm)) return null;
  for (const [type, keywords] of A.concat(HEADING_KEYWORDS, EXACT_HEADINGS)) {
    if (A.includes(keywords, norm)) return { type, title: trimmed };
  }
  if (pipe(trimmed, S.splitByRe(/\s+/), A.length) > 5) return null;
  // Chinese puts no space between words, so a whole sentence counts as one
  // word above. A Chinese heading is a few characters long.
  if (/\p{Script=Han}/u.test(trimmed) && S.length(trimmed) > 8) return null;
  for (const [type, keywords] of HEADING_KEYWORDS) {
    if (A.some(keywords, (keyword) => S.includes(norm, keyword))) {
      return { type, title: trimmed, partial: true };
    }
  }
  if (looksLikeAllCapsHeading(trimmed)) {
    return { type: "custom", title: toTitleCase(trimmed) };
  }
  if (styledAsHeading && looksLikeStyledHeading(trimmed)) {
    return { type: "custom", title: trimmed };
  }
  return null;
}
