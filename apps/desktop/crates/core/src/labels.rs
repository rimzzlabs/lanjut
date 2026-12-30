//! The fixed words of the document, per language: headings, months, and
//! proficiency levels. It mirrors `packages/resume/src/labels.ts` and
//! `levels.ts`.

use crate::registry::SectionKind;

pub struct Labels {
    pub id: &'static str,
    /// The language's own name, for the menu.
    pub name: &'static str,
    /// The headings, in the canonical order, without the custom section.
    headings: [&'static str; 9],
    pub present: &'static str,
    pub months: [&'static str; 12],
    /// Prints the year before the month, with this text after the year.
    pub year_first: Option<&'static str>,
    /// Prints the family name first, with no space.
    pub family_name_first: bool,
    skill_levels: [&'static str; 4],
    language_levels: [&'static str; 5],
}

pub const SKILL_LEVELS: [&str; 4] = ["Beginner", "Intermediate", "Advanced", "Expert"];
pub const LANGUAGE_LEVELS: [&str; 5] = [
    "Native",
    "Fluent",
    "Professional",
    "Conversational",
    "Basic",
];

pub const LANGUAGES: [Labels; 7] = [
    Labels {
        id: "en",
        name: "English",
        headings: [
            "Summary",
            "Experience",
            "Internship",
            "Projects",
            "Organizations",
            "Education",
            "Certificates",
            "Skills",
            "Languages",
        ],
        present: "Present",
        months: [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        year_first: None,
        family_name_first: false,
        skill_levels: ["Beginner", "Intermediate", "Advanced", "Expert"],
        language_levels: [
            "Native",
            "Fluent",
            "Professional",
            "Conversational",
            "Basic",
        ],
    },
    Labels {
        id: "id",
        name: "Bahasa Indonesia",
        headings: [
            "Ringkasan",
            "Pengalaman",
            "Magang",
            "Proyek",
            "Organisasi",
            "Pendidikan",
            "Sertifikat",
            "Keahlian",
            "Bahasa",
        ],
        present: "Sekarang",
        months: [
            "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
        ],
        year_first: None,
        family_name_first: false,
        skill_levels: ["Pemula", "Menengah", "Mahir", "Ahli"],
        language_levels: [
            "Penutur asli",
            "Fasih",
            "Profesional",
            "Percakapan",
            "Dasar",
        ],
    },
    Labels {
        id: "fr",
        name: "Français",
        headings: [
            "Synthèse",
            "Expérience",
            "Stage",
            "Projets",
            "Associations",
            "Formation",
            "Certifications",
            "Compétences",
            "Langues",
        ],
        present: "Présent",
        months: [
            "Janv", "Févr", "Mars", "Avr", "Mai", "Juin", "Juil", "Août", "Sept", "Oct", "Nov",
            "Déc",
        ],
        year_first: None,
        family_name_first: false,
        skill_levels: ["Débutant", "Intermédiaire", "Avancé", "Expert"],
        language_levels: [
            "Langue maternelle",
            "Courant",
            "Professionnel",
            "Intermédiaire",
            "Notions",
        ],
    },
    Labels {
        id: "es",
        name: "Español",
        headings: [
            "Resumen",
            "Experiencia",
            "Prácticas",
            "Proyectos",
            "Organizaciones",
            "Educación",
            "Certificaciones",
            "Habilidades",
            "Idiomas",
        ],
        present: "Actualidad",
        months: [
            "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sept", "Oct", "Nov", "Dic",
        ],
        year_first: None,
        family_name_first: false,
        skill_levels: ["Principiante", "Intermedio", "Avanzado", "Experto"],
        language_levels: [
            "Nativo",
            "Fluido",
            "Profesional",
            "Conversacional",
            "Básico",
        ],
    },
    Labels {
        id: "de",
        name: "Deutsch",
        headings: [
            "Profil",
            "Berufserfahrung",
            "Praktika",
            "Projekte",
            "Engagement",
            "Ausbildung",
            "Zertifikate",
            "Kenntnisse",
            "Sprachen",
        ],
        present: "heute",
        months: [
            "Jan", "Feb", "März", "Apr", "Mai", "Juni", "Juli", "Aug", "Sept", "Okt", "Nov", "Dez",
        ],
        year_first: None,
        family_name_first: false,
        skill_levels: ["Anfänger", "Fortgeschritten", "Erfahren", "Experte"],
        language_levels: [
            "Muttersprache",
            "Fließend",
            "Verhandlungssicher",
            "Gut",
            "Grundlagen",
        ],
    },
    Labels {
        id: "pt",
        name: "Português",
        headings: [
            "Resumo",
            "Experiência",
            "Estágios",
            "Projetos",
            "Organizações",
            "Formação",
            "Certificações",
            "Habilidades",
            "Idiomas",
        ],
        present: "Atual",
        months: [
            "Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez",
        ],
        year_first: None,
        family_name_first: false,
        skill_levels: ["Iniciante", "Intermediário", "Avançado", "Especialista"],
        language_levels: ["Nativo", "Fluente", "Profissional", "Conversação", "Básico"],
    },
    Labels {
        id: "zh",
        name: "简体中文",
        headings: [
            "个人简介",
            "工作经历",
            "实习经历",
            "项目经历",
            "社团经历",
            "教育背景",
            "证书",
            "技能",
            "语言能力",
        ],
        present: "至今",
        months: [
            "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
        ],
        year_first: Some("年"),
        family_name_first: true,
        skill_levels: ["了解", "熟悉", "熟练", "精通"],
        language_levels: ["母语", "流利", "工作熟练", "日常交流", "基础"],
    },
];

/// The words of a language, or the English ones for an unknown id.
pub fn labels(language: &str) -> &'static Labels {
    LANGUAGES
        .iter()
        .find(|labels| labels.id == language)
        .unwrap_or(&LANGUAGES[0])
}

impl Labels {
    pub fn heading(&self, kind: SectionKind) -> &'static str {
        self.headings.get(kind as usize).copied().unwrap_or("")
    }

    /// The printed word for a stored level. A level typed by hand stays as it is.
    pub fn level(&self, kind: SectionKind, value: &str) -> String {
        let (known, printed): (&[&str], &[&str]) = if kind == SectionKind::Skills {
            (&SKILL_LEVELS, &self.skill_levels)
        } else {
            (&LANGUAGE_LEVELS, &self.language_levels)
        };
        known
            .iter()
            .position(|level| *level == value)
            .map_or(value, |index| printed[index])
            .into()
    }
}
