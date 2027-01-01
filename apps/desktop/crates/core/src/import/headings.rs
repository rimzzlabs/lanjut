//! Tells the section headings of an extracted résumé from its other lines.
//! It mirrors `packages/resume/src/import/headings.ts`.

use std::sync::LazyLock;

use regex::Regex;

use super::js::{re, word_count};
use crate::registry::SectionKind;
use crate::text::{js_len, js_trim};

/// The heading words of each section type, in every document language.
const HEADING_KEYWORDS: &[(SectionKind, &[&str])] = &[
    (
        SectionKind::Summary,
        &[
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
    ),
    (
        SectionKind::Experience,
        &[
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
    ),
    (
        SectionKind::Internship,
        &[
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
    ),
    (
        SectionKind::Projects,
        &[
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
    ),
    (
        SectionKind::Organizations,
        &[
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
    ),
    (
        SectionKind::Education,
        &[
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
    ),
    (
        SectionKind::Certifications,
        &[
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
    ),
    (
        SectionKind::Skills,
        &[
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
    ),
    (
        SectionKind::Languages,
        &[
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
    ),
];

/// Headings that match only as the whole line, because their words also stand
/// in ordinary lines.
const EXACT_HEADINGS: &[(SectionKind, &[&str])] = &[
    (
        SectionKind::Projects,
        &[
            "selected work",
            "karya pilihan",
            "campaigns",
            "kampanye",
            "campagnes",
            "campañas",
            "kampagnen",
            "campanhas",
        ],
    ),
    (
        SectionKind::Organizations,
        &[
            "teaching and service",
            "pengajaran dan pengabdian",
            "docencia y servicio",
            "enseignement et service à la communauté",
        ],
    ),
    (
        SectionKind::Internship,
        &[
            "clinical placements",
            "clinical placement",
            "praktik klinik",
        ],
    ),
    (
        SectionKind::Custom,
        &[
            "formación impartida",
            "formations dispensées",
            "发表论文",
            "论文与演讲",
            "获奖经历",
            "基金与奖项",
            "培训与讲座",
        ],
    ),
];

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Heading {
    pub kind: SectionKind,
    /// The text as it should appear, for the title of a custom section.
    pub title: String,
    /// The line only contains a heading word, as "Bahasa Jepang" does.
    pub partial: bool,
}

static HAN: LazyLock<Regex> = LazyLock::new(|| re(r"\p{Script=Han}"));
static LETTER: LazyLock<Regex> = LazyLock::new(|| re(r"\p{L}"));

fn normalize(line: &str) -> String {
    let lower = js_trim(line).to_lowercase();
    let cut = lower.trim_end_matches(|c| {
        crate::text::is_js_space(c) || matches!(c, ':' | '•' | '·' | '.' | '-' | '–' | '—' | '|')
    });
    js_trim(cut).into()
}

/// Two or more words, or one word of six letters, so AWS or IEEE is no heading.
fn is_all_caps_heading(line: &str) -> bool {
    let letters = line.chars().filter(char::is_ascii_alphabetic);
    let (mut count, mut lower) = (0, false);
    for letter in letters {
        count += 1;
        lower |= letter.is_ascii_lowercase();
    }
    count >= 2 && !lower && (word_count(js_trim(line)) >= 2 || count >= 6)
}

/// A line set like the known headings. A sentence ends in punctuation.
fn is_styled_heading(line: &str) -> bool {
    LETTER.is_match(line) && !line.ends_with(['.', ',', ';', ':', '!', '?'])
}

fn to_title_case(line: &str) -> String {
    let mut after_word = false;
    let titled: String = line
        .to_lowercase()
        .chars()
        .map(|c| {
            let starts = !after_word;
            after_word = c.is_ascii_alphanumeric() || c == '_';
            if starts { c.to_ascii_uppercase() } else { c }
        })
        .collect();
    js_trim(&titled).into()
}

/// The section heading that a line is, or nothing for a body line. Only a
/// short line counts, and one that no word names must be in capitals or set
/// like the known headings.
pub(super) fn detect_heading(line: &str, styled_as_heading: bool) -> Option<Heading> {
    let trimmed = js_trim(line);
    let norm = normalize(trimmed);
    if norm.is_empty() {
        return None;
    }
    let found = |kind: SectionKind, title: String, partial: bool| {
        Some(Heading {
            kind,
            title,
            partial,
        })
    };
    let mut all = HEADING_KEYWORDS.iter().chain(EXACT_HEADINGS);
    if let Some((kind, _)) = all.find(|(_, words)| words.contains(&norm.as_str())) {
        return found(*kind, trimmed.into(), false);
    }
    if word_count(trimmed) > 5 {
        return None;
    }
    // Chinese puts no space between words, so a sentence counts as one word.
    if js_len(trimmed) > 8 && HAN.is_match(trimmed) {
        return None;
    }
    let mut parts = HEADING_KEYWORDS.iter();
    if let Some((kind, _)) = parts.find(|(_, words)| words.iter().any(|word| norm.contains(word))) {
        return found(*kind, trimmed.into(), true);
    }
    if is_all_caps_heading(trimmed) {
        return found(SectionKind::Custom, to_title_case(trimmed), false);
    }
    if styled_as_heading && is_styled_heading(trimmed) {
        return found(SectionKind::Custom, trimmed.into(), false);
    }
    None
}
