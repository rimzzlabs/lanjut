//! The words of the editor, the same as in `packages/i18n/messages/en.json`.

use lanjut_core::readiness::Check;
use lanjut_core::registry::SectionKind;
use lanjut_core::words::fill;

use crate::word::Word::{self, Key, Ours, Own};

/// The label of a field and its placeholder, which have one key.
macro_rules! pair {
    ($key:literal) => {
        (Key($key), Key(concat!($key, "Placeholder")))
    };
}

pub const UNDO: Word = Key("editor.chrome.undo");
pub const REDO: Word = Key("editor.chrome.redo");
pub const CONTENT: Word = Key("editor.chrome.tabContent");
pub const LAYOUT: Word = Key("editor.chrome.tabLayout");
pub const STYLING: Word = Key("editor.chrome.tabStyling");
pub const DOCUMENT: Word = Key("editor.chrome.tabDocument");
pub const ORDER: Word = Key("editor.chrome.sectionOrder");
pub const EXPERIENCE_FIRST: Word = Key("editor.chrome.orderExperienceFirst");
pub const SKILLS_FIRST: Word = Key("editor.chrome.orderSkillsFirst");
pub const SHOW: Word = Key("editor.chrome.showSection");
pub const HIDE: Word = Key("editor.chrome.hideSection");
pub const ADD_SECTION: Word = Key("editor.chrome.addSection");
pub const PROFICIENCY: Word = Key("editor.skills.proficiency");
pub const SHOW_PROFICIENCY: Word = Key("editor.skills.proficiencyLabel");
pub const COLUMNS: Word = Key("editor.skills.columnsLabel");
pub const UNKNOWN_SECTION: Word = Ours([
    "This version of Lanjut cannot edit this section. It stays in the résumé.",
    "Versi Lanjut ini nggak bisa mengedit bagian ini. Bagiannya tetap ada di CV.",
    "Cette version de Lanjut ne peut pas modifier cette section. Elle reste dans le CV.",
    "Esta versión de Lanjut no puede editar esta sección. Se queda en el CV.",
    "Diese Version von Lanjut kann diesen Abschnitt nicht bearbeiten. Er bleibt im Lebenslauf.",
    "Esta versão do Lanjut não consegue editar esta seção. Ela continua no currículo.",
    "这个版本的 Lanjut 无法编辑这个部分。它会保留在简历中。",
]);

pub mod rich {
    use super::{Key, Word};

    pub const UNDO: Word = Key("editor.richText.undo");
    pub const REDO: Word = Key("editor.richText.redo");
    pub const BOLD: Word = Key("editor.richText.bold");
    pub const ITALIC: Word = Key("editor.richText.italic");
    pub const UNDERLINE: Word = Key("editor.richText.underline");
    pub const BULLETS: Word = Key("editor.richText.bulletList");
    pub const NUMBERS: Word = Key("editor.richText.orderedList");
    pub const LINK: Word = Key("editor.richText.link");
    pub const LINK_PLACEHOLDER: Word = Key("editor.richText.linkPlaceholder");
    pub const APPLY: Word = Key("editor.richText.apply");
    pub const REMOVE_LINK: Word = Key("editor.richText.removeLink");
}

pub mod personal {
    use super::{Key, Own, Word, fill};
    use lanjut_core::links::MAX_LINKS;

    pub const TITLE: Word = Key("editor.personal.accordionTitle");
    pub const INFORMATION: Word = Key("editor.personal.personalInfo");
    pub const LINKS: Word = Key("editor.personal.links.title");
    pub fn links_hint() -> String {
        fill("editor.personal.links.description", &[("max", &MAX_LINKS)])
    }
    pub const ADD_LINK: Word = Key("editor.personal.links.add");
    pub fn links_full() -> String {
        fill("editor.personal.links.full", &[("max", &MAX_LINKS)])
    }
    pub const PLATFORM: Word = Key("editor.personal.links.platform");
    pub const URL_PLACEHOLDER: Word = Key("editor.personal.links.urlPlaceholder");
    pub const HANDLE_PLACEHOLDER: Word = Key("editor.personal.links.handlePlaceholder");
    pub const NOT_AN_ADDRESS: Word = Key("editor.personal.links.notAnAddress");
    pub const PHONE_HINT: Word = Key("editor.personal.phoneOptional");
    pub const PHOTO: Word = Key("editor.personal.photo");
    pub const PHOTO_ADD: Word = Key("editor.personal.photoAdd");
    pub const PHOTO_REPLACE: Word = Key("editor.personal.photoReplace");
    pub const PHOTO_REMOVE: Word = Key("editor.personal.photoRemove");
    pub const PHOTO_DROP: Word = Key("editor.personal.photoDropHint");
    pub const PHOTO_HINT: Word = Key("editor.personal.photoHint");
    pub const PHOTO_ERROR: Word = Key("editor.personal.photoError");
    pub const PHOTO_PASTED: Word = Key("editor.personal.photoPasted");
    pub const PHOTO_SIZE: Word = Key("editor.personal.photoSize");
    pub const PHOTO_RADIUS: Word = Key("editor.personal.photoRadius");
    pub const PHOTO_ALIGN: Word = Key("editor.personal.photoAlign");
    pub const PHOTO_PLACES: [Word; 3] = [
        Key("editor.personal.photoAlignTop"),
        Key("editor.personal.photoAlignCenter"),
        Key("editor.personal.photoAlignBottom"),
    ];

    /// The label and the placeholder of a field of the header.
    pub fn field(key: &str) -> (Word, Word) {
        match key {
            "firstName" => pair!("editor.personal.firstName"),
            "lastName" => pair!("editor.personal.lastName"),
            "jobTitle" => pair!("editor.personal.jobTitle"),
            "email" => pair!("editor.personal.email"),
            "phone" => pair!("editor.personal.phone"),
            "city" => pair!("editor.personal.cityState"),
            "country" => pair!("editor.personal.country"),
            _ => (Own(""), Own("")),
        }
    }

    pub fn platform(id: &str, label: &'static str) -> Word {
        match id {
            "website" => Key("editor.personal.links.website"),
            "other" => Key("editor.personal.links.other"),
            _ => Own(label),
        }
    }

    pub const GROUPS: [(Word, &[&str]); 6] = [
        (
            Key("editor.personal.links.groups.general"),
            &["linkedin", "website"],
        ),
        (
            Key("editor.personal.links.groups.software"),
            &["github", "gitlab", "stackoverflow", "kaggle", "huggingface"],
        ),
        (
            Key("editor.personal.links.groups.creative"),
            &[
                "behance",
                "dribbble",
                "artstation",
                "figma",
                "vimeo",
                "soundcloud",
            ],
        ),
        (
            Key("editor.personal.links.groups.media"),
            &["medium", "substack", "youtube", "instagram", "tiktok", "x"],
        ),
        (
            Key("editor.personal.links.groups.research"),
            &["scholar", "orcid", "researchgate"],
        ),
        (Key("editor.personal.links.groups.other"), &["other"]),
    ];

    pub fn address(name: &str) -> String {
        fill("editor.personal.links.urlFor", &[("name", &name)])
    }

    pub fn remove(name: &str) -> String {
        fill("editor.personal.links.remove", &[("name", &name)])
    }
}

/// The words of one kind of section.
pub struct Section {
    pub title: Word,
    pub add: Word,
    pub empty: Word,
    pub empty_hint: Word,
    pub present: Word,
}

pub fn section(kind: SectionKind) -> Section {
    let section = |title, add, empty, empty_hint, present| Section {
        title,
        add,
        empty,
        empty_hint,
        present,
    };
    match kind {
        SectionKind::Summary => section(
            Key("editor.summary.accordionTitle"),
            Own(""),
            Own(""),
            Own(""),
            Own(""),
        ),
        SectionKind::Experience => section(
            Key("editor.experience.accordionTitle"),
            Key("editor.experience.add"),
            Key("editor.experience.emptyTitle"),
            Key("editor.experience.emptyDescription"),
            Key("editor.experience.present"),
        ),
        SectionKind::Internship => section(
            Key("editor.internship.accordionTitle"),
            Key("editor.internship.add"),
            Key("editor.internship.emptyTitle"),
            Key("editor.internship.emptyDescription"),
            Key("editor.internship.present"),
        ),
        SectionKind::Projects => section(
            Key("editor.projects.accordionTitle"),
            Key("editor.projects.add"),
            Key("editor.projects.emptyTitle"),
            Key("editor.projects.emptyDescription"),
            Key("editor.projects.present"),
        ),
        SectionKind::Organizations => section(
            Key("editor.organizations.accordionTitle"),
            Key("editor.organizations.add"),
            Key("editor.organizations.emptyTitle"),
            Key("editor.organizations.emptyDescription"),
            Key("editor.organizations.present"),
        ),
        SectionKind::Education => section(
            Key("editor.education.accordionTitle"),
            Key("editor.education.add"),
            Key("editor.education.emptyTitle"),
            Key("editor.education.emptyDescription"),
            Key("editor.education.present"),
        ),
        SectionKind::Certifications => section(
            Key("editor.certifications.accordionTitle"),
            Key("editor.certifications.add"),
            Key("editor.certifications.emptyTitle"),
            Key("editor.certifications.emptyDescription"),
            Own(""),
        ),
        SectionKind::Skills => section(
            Key("editor.skills.accordionTitle"),
            Key("editor.skills.add"),
            Key("editor.skills.emptyTitle"),
            Key("editor.skills.emptyDescription"),
            Own(""),
        ),
        SectionKind::Languages => section(
            Key("editor.languages.accordionTitle"),
            Key("editor.languages.add"),
            Key("editor.languages.emptyTitle"),
            Key("editor.languages.emptyDescription"),
            Own(""),
        ),
        SectionKind::Custom => section(
            Key("editor.custom.defaultTitle"),
            Key("editor.custom.addEntry"),
            Key("editor.custom.emptyTitle"),
            Key("editor.custom.emptyDescription"),
            Key("editor.custom.present"),
        ),
    }
}

/// The label and the placeholder of a field of an entry.
pub fn field(kind: SectionKind, key: &str) -> (Word, Word) {
    use SectionKind::{
        Certifications, Custom, Education, Experience, Internship, Languages, Organizations,
        Projects, Skills, Summary,
    };
    match (kind, key) {
        (Summary, _) => (
            Key("editor.summary.label"),
            Key("editor.summary.placeholder"),
        ),
        (Experience, "title") => pair!("editor.experience.jobTitle"),
        (Experience, "company") => pair!("editor.experience.company"),
        (Experience, "location") => pair!("editor.experience.location"),
        (Experience, "companyContext") => pair!("editor.experience.companyContext"),
        (Experience, "website") => pair!("editor.experience.companyWebsite"),
        (Experience, "description") => pair!("editor.experience.summary"),
        (Internship, "title") => pair!("editor.internship.role"),
        (Internship, "company") => pair!("editor.internship.company"),
        (Internship, "location") => pair!("editor.internship.location"),
        (Internship, "companyContext") => pair!("editor.internship.companyContext"),
        (Internship, "website") => pair!("editor.internship.companyWebsite"),
        (Internship, "description") => pair!("editor.internship.summary"),
        (Projects, "title") => pair!("editor.projects.name"),
        (Projects, "company") => pair!("editor.projects.role"),
        (Projects, "website") => pair!("editor.projects.url"),
        (Projects, "description") => pair!("editor.projects.summary"),
        (Organizations, "role") => pair!("editor.organizations.role"),
        (Organizations, "organization") => pair!("editor.organizations.organization"),
        (Organizations, "description") => pair!("editor.organizations.summary"),
        (Education, "location") => pair!("editor.education.location"),
        (Education, "institution") => pair!("editor.education.institution"),
        (Education, "degree") => pair!("editor.education.degree"),
        (Education, _) => pair!("editor.education.details"),
        (Certifications, "name") => pair!("editor.certifications.name"),
        (Certifications, "issuer") => pair!("editor.certifications.issuer"),
        (Certifications, _) => pair!("editor.certifications.url"),
        (Skills, _) => (
            Key("editor.skills.add"),
            Key("editor.skills.namePlaceholder"),
        ),
        (Languages, _) => (
            Key("editor.languages.add"),
            Key("editor.languages.namePlaceholder"),
        ),
        (Custom, "title") => pair!("editor.custom.entryTitle"),
        (Custom, "subtitle") => pair!("editor.custom.entrySubtitle"),
        (Custom, "body") => (
            Key("editor.custom.bodyLabel"),
            Key("editor.custom.bodyPlaceholder"),
        ),
        (Custom, _) => pair!("editor.custom.entryDescription"),
        _ => (Own(""), Own("")),
    }
}

pub const fn remove(kind: SectionKind) -> Word {
    match kind {
        SectionKind::Experience => Key("editor.experience.remove"),
        SectionKind::Internship => Key("editor.internship.remove"),
        SectionKind::Projects => Key("editor.projects.remove"),
        SectionKind::Organizations => Key("editor.organizations.remove"),
        SectionKind::Education => Key("editor.education.remove"),
        SectionKind::Certifications => Key("editor.certifications.remove"),
        SectionKind::Skills => Key("editor.skills.remove"),
        SectionKind::Languages => Key("editor.languages.remove"),
        SectionKind::Custom => Key("editor.custom.removeEntry"),
        SectionKind::Summary => Own(""),
    }
}

pub mod dates {
    use super::{Key, Word};

    pub const START: Word = Key("editor.dateRange.startDate");
    pub const START_PLACEHOLDER: Word = Key("editor.dateRange.startPlaceholder");
    pub const END: Word = Key("editor.dateRange.endDate");
    pub const END_PLACEHOLDER: Word = Key("editor.dateRange.endPlaceholder");
    /// What the checkbox shows. The stored value is `lanjut_core::dates::PRESENT`.
    pub const PRESENT: Word = Key("editor.dateRange.present");
    pub const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
}

pub const REORDER_SECTION: Word = Key("editor.chrome.reorderSection");

/// The name of the grip of an entry.
pub const fn reorder(kind: SectionKind) -> Word {
    match kind {
        SectionKind::Skills => Key("editor.skills.reorder"),
        SectionKind::Languages => Key("editor.languages.reorder"),
        _ => Key("editor.certifications.reorder"),
    }
}

pub mod custom {
    use super::{Key, Word};

    /// What a section without a name shows.
    pub const BLANK: Word = Key("editor.custom.defaultTitle");
    pub const VARIANTS: [Word; 2] = [
        Key("editor.custom.variantText"),
        Key("editor.custom.variantList"),
    ];
    pub const MENU: Word = Key("editor.custom.menuLabel");
    pub const RENAME: Word = Key("editor.custom.rename");
    pub const DELETE: Word = Key("editor.custom.remove");
    pub const ADD_TITLE: Word = Key("editor.custom.addHeading");
    pub const ADD_HINT: Word = Key("editor.custom.addDescription");
    pub const RENAME_TITLE: Word = Key("editor.custom.renameHeading");
    pub const RENAME_HINT: Word = Key("editor.custom.renameDescription");
    pub const NAME: Word = Key("editor.custom.nameLabel");
    pub const NAME_PLACEHOLDER: Word = Key("editor.custom.namePlaceholder");
    pub const CANCEL: Word = Key("forms.common.cancel");
    pub const REQUIRED: Word = Key("forms.validation.sectionTitleRequired");
    pub const SAVE: Word = Key("forms.common.save");
}

pub mod styling {
    use super::{Key, Own, Word, fill};
    use crate::copy::number::decimal;

    pub const GENERAL: Word = Key("editor.styling.general");
    pub const GENERAL_HINT: Word = Key("editor.styling.generalHint");
    pub const LANGUAGE: Word = Key("editor.layout.documentLanguage");
    pub const ICONS: Word = Key("editor.layout.documentIcons");
    pub const TYPOGRAPHY: Word = Key("editor.styling.typography");
    pub const TYPOGRAPHY_HINT: Word = Key("editor.styling.typographyHint");
    pub const RESET_TYPOGRAPHY: Word = Key("editor.styling.resetTypography");
    pub const FONT: Word = Key("editor.layout.documentFont");
    pub const DEFAULT: Word = Key("editor.layout.templateDefault");
    pub const FONT_GROUPS: [(&str, Word); 3] = [
        ("sans", Key("editor.layout.fontSans")),
        ("serif", Key("editor.layout.fontSerif")),
        ("mono", Key("editor.layout.fontMono")),
    ];
    pub const NAME_SIZE: Word = Key("editor.layout.fontSizeName");
    pub const TITLE_SIZE: Word = Key("editor.layout.fontSizeTitle");
    pub const BODY_SIZE: Word = Key("editor.layout.fontSizeBody");
    pub const SPACING: Word = Key("editor.styling.spacing");
    pub const SPACING_HINT: Word = Key("editor.styling.spacingHint");
    pub const RESET_SPACING: Word = Key("editor.styling.resetSpacing");
    pub const DENSITY: Word = Key("editor.styling.density");
    pub const DENSITIES: [Word; 3] = [
        Key("editor.styling.compact"),
        Key("editor.styling.balanced"),
        Key("editor.styling.airy"),
    ];
    pub const SECTIONS: Word = Key("editor.styling.betweenSections");
    pub const LINES: Word = Key("editor.styling.betweenLines");
    pub const LETTERS: Word = Key("editor.styling.betweenLetters");
    pub const LABELS: Word = Key("editor.styling.contactLabels");
    pub const LABELS_HINT: Word = Key("editor.styling.contactLabelsHint");
    pub const RESET_LABELS: Word = Key("editor.styling.resetContactLabels");
    pub const LABELS_EMPTY: Word = Key("editor.styling.contactLabelsEmpty");
    pub const EMAIL: Word = Key("editor.styling.labelEmail");
    pub const LABELS_WARNING: Word = Key("editor.styling.contactLabelsWarningTitle");
    pub const LABELS_WARNING_BODY: Word = Key("editor.styling.contactLabelsWarning");
    pub const LABELS_EMAIL_WARNING: Word = Key("editor.styling.contactLabelsEmailWarning");
    pub const COLORS: Word = Key("editor.styling.colors");
    pub const COLORS_HINT: Word = Key("editor.styling.colorsHint");
    pub const RESET_COLORS: Word = Key("editor.styling.resetColors");
    /// The parts that take a color, with their names.
    pub const PARTS: [(&str, Word); 4] = [
        ("name", Key("editor.styling.colorName")),
        ("heading", Key("editor.styling.colorHeading")),
        ("rule", Key("editor.styling.colorRule")),
        ("link", Key("editor.styling.colorLink")),
    ];
    /// The name of a color that the list offers.
    pub fn swatch(name: &'static str) -> Word {
        match name {
            "Navy" => Key("editor.styling.swatches.navy"),
            "Blue" => Key("editor.styling.swatches.blue"),
            "Teal" => Key("editor.styling.swatches.teal"),
            "Green" => Key("editor.styling.swatches.green"),
            "Red" => Key("editor.styling.swatches.red"),
            "Purple" => Key("editor.styling.swatches.purple"),
            "Rust" => Key("editor.styling.swatches.rust"),
            "Slate" => Key("editor.styling.swatches.slate"),
            _ => Own(name),
        }
    }

    pub const TEMPLATE_COLOR: Word = Key("editor.styling.colorTemplate");
    pub const HEX: Word = Key("editor.styling.colorHex");
    pub const HEX_PLACEHOLDER: Word = Key("editor.styling.colorHexPlaceholder");
    pub const HEX_INVALID: Word = Key("editor.styling.colorInvalid");

    pub fn too_light(ratio: f64, floor: f64) -> String {
        let ratio = decimal(&tenths(ratio).to_string());
        fill(
            "editor.styling.colorTooLight",
            &[("ratio", &ratio), ("min", &floor)],
        )
    }

    pub fn contrast(level: &str, ratio: f64) -> String {
        fill(
            "editor.styling.contrast",
            &[
                ("level", &level),
                ("ratio", &decimal(&tenths(ratio).to_string())),
            ],
        )
    }

    /// One digit after the point at most, as in "5" and "4.5".
    fn tenths(ratio: f64) -> f64 {
        (ratio * 10.0).round() / 10.0
    }

    #[test]
    fn a_whole_contrast_has_no_point() {
        assert_eq!(contrast("AA", 5.02), "AA 5:1");
        assert_eq!(contrast("AA", 4.54), "AA 4.5:1");
    }
}

pub mod document {
    use super::{Key, Word, fill};

    pub const PASTED: Word = Key("editor.paste.pastedTitle");
    pub const DOWNLOAD: Word = Key("editor.document.downloadHeading");
    pub const DOWNLOAD_HINT: Word = Key("editor.document.downloadHint");
    pub const BACKUP: Word = Key("editor.document.backupHeading");
    pub const BACKUP_HINT: Word = Key("editor.document.backupHint");
    pub const COPY: Word = Key("editor.document.copy");
    pub const COPIED: Word = Key("editor.document.copied");
    pub const IMPORT: Word = Key("editor.document.importHeading");
    pub const IMPORT_HINT: Word = Key("editor.document.importHint");
    pub const OR: Word = Key("editor.document.or");
    pub const PASTE: Word = Key("editor.paste.open");
    pub const PASTE_HINT: Word = Key("editor.paste.description");
    pub const PASTE_LABEL: Word = Key("editor.paste.label");
    pub const PASTE_HERE: Word = Key("editor.paste.placeholder");
    pub const PASTE_READY: Word = Key("editor.paste.ready");
    pub const PASTE_IMPORT: Word = Key("editor.paste.import");
    pub const PASTE_REPLACE: Word = Key("editor.paste.replace");
    pub const PASTE_CREATE: Word = Key("editor.paste.createNew");
    pub const PASTE_SCHEMA: Word = Key("editor.paste.schemaError");
    pub const IMPORTED: Word = Key("editor.paste.imported");

    pub fn paste_syntax(format: &str) -> String {
        fill("editor.paste.syntaxError", &[("format", &format)])
    }

    pub fn more_problems(count: usize) -> String {
        fill("editor.paste.moreIssues", &[("count", &count)])
    }

    pub const REPLACE_PROMPT: Word = Key("editor.document.replacePrompt");
    pub const REPLACE: Word = Key("editor.document.replace");
    pub const CREATE_NEW: Word = Key("editor.document.createNew");
}

pub mod tabs {
    use super::{Key, Word, fill};

    pub const RENAME_FAILED: Word = Key("editor.resumeTabs.renameFailed");
    pub const ADD: Word = Key("editor.resumeTabs.add");
    pub const NEW: Word = Key("editor.resumeTabs.new");
    pub const SEARCH: Word = Key("editor.resumeTabs.search");
    pub const OPEN: Word = Key("editor.resumeTabs.isOpen");
    pub const RENAME: Word = Key("platform.grid.rename");
    pub const DUPLICATE: Word = Key("platform.grid.duplicate");
    pub const LEFT: Word = Key("editor.resumeTabs.moveLeft");
    pub const RIGHT: Word = Key("editor.resumeTabs.moveRight");
    pub const CLOSE: Word = Key("ui.close");
    pub const DELETE: Word = Key("platform.grid.delete");

    pub fn close(title: &str) -> String {
        fill("editor.resumeTabs.close", &[("title", &title)])
    }

    pub fn edited(when: &str) -> String {
        fill("editor.resumeTabs.lastEdited", &[("time", &when)])
    }

    pub fn no_match(query: &str) -> String {
        fill("editor.resumeTabs.noMatch", &[("query", &query)])
    }
}

pub mod readiness {
    use super::{Check, Key, Word, fill};
    use lanjut_core::readiness::{BULLETS_MIN, SKILLS_MIN, SUMMARY_MIN_WORDS};

    pub const READY: Word = Key("editor.readiness.ready");
    pub const TITLE: Word = Key("editor.readiness.title");
    pub const HINT: Word = Key("editor.readiness.description");
    pub const READY_HINT: Word = Key("editor.readiness.readyDescription");
    pub const COMPLETE: Word = Key("editor.readiness.sectionDone");
    pub const NEEDS_WORK: Word = Key("editor.readiness.sectionTodo");

    pub fn check(check: Check) -> String {
        let key = match check {
            Check::Name => Key("editor.readiness.checks.name"),
            Check::JobTitle => Key("editor.readiness.checks.jobTitle"),
            Check::Email => Key("editor.readiness.checks.email"),
            Check::Location => Key("editor.readiness.checks.location"),
            Check::Experience => Key("editor.readiness.checks.experience"),
            Check::Education => Key("editor.readiness.checks.education"),
            Check::ContactLabels => Key("editor.readiness.checks.contactLabels"),
            Check::Summary => {
                return fill(
                    "editor.readiness.checks.summary",
                    &[("min", &SUMMARY_MIN_WORDS)],
                );
            }
            Check::Bullets => {
                return fill("editor.readiness.checks.bullets", &[("min", &BULLETS_MIN)]);
            }
            Check::Skills => {
                return fill("editor.readiness.checks.skills", &[("min", &SKILLS_MIN)]);
            }
        };
        key.into()
    }
}

pub mod leftovers {
    use super::{Key, Ours, Word, fill};

    pub fn button(count: usize) -> String {
        fill("editor.leftovers.button", &[("count", &count)])
    }

    pub const TITLE: Word = Key("editor.leftovers.title");
    pub const DESCRIPTION: Word = Key("editor.leftovers.description");
    pub const COPY: Word = Key("editor.leftovers.copy");
    pub const COPIED: Word = Key("editor.document.copied");
    pub const CLOSE: Word = Key("editor.leftovers.close");
    pub const DISMISS: Word = Key("editor.leftovers.dismiss");
    pub const NOT_KEPT: Word = Ours([
        "The unplaced text was not saved",
        "Teks yang nggak bisa ditempatkan gagal disimpan",
        "Le texte non placé n'a pas été enregistré",
        "No se guardó el texto sin ubicar",
        "Der Text ohne Zuordnung wurde nicht gespeichert",
        "O texto que não coube não foi salvo",
        "未能归类的文字没有保存",
    ]);
}
