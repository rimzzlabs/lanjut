//! The words of the editor, the same as in `packages/i18n/messages/en.json`.

use lanjut_core::readiness::Check;
use lanjut_core::registry::SectionKind;

pub const UNDO: &str = "Undo";
pub const REDO: &str = "Redo";
pub const CONTENT: &str = "Content";
pub const LAYOUT: &str = "Layout";
pub const STYLING: &str = "Styling";
pub const DOCUMENT: &str = "Document";
pub const ORDER: &str = "Section order";
pub const EXPERIENCE_FIRST: &str = "Experience first";
pub const SKILLS_FIRST: &str = "Skills first";
pub const SHOW: &str = "Show section";
pub const HIDE: &str = "Hide section";
pub const ADD_SECTION: &str = "Custom Section";
pub const PROFICIENCY: &str = "Proficiency";
pub const SHOW_PROFICIENCY: &str = "Show proficiency";
pub const COLUMNS: &str = "Columns";
pub const UNKNOWN_SECTION: &str =
    "This version of Lanjut cannot edit this section. It stays in the resume.";

pub fn other_template(id: &str) -> String {
    format!(
        "This resume uses the template “{id}”, which the desktop app cannot draw yet. The preview and the PDF use Awal. The resume keeps “{id}” until you pick another template."
    )
}

pub mod rich {
    pub const UNDO: &str = "Undo";
    pub const REDO: &str = "Redo";
    pub const BOLD: &str = "Bold";
    pub const ITALIC: &str = "Italic";
    pub const BULLETS: &str = "Bullet list";
    pub const NUMBERS: &str = "Ordered list";
    pub const LINK: &str = "Link";
    pub const LINK_PLACEHOLDER: &str = "https://example.com";
    pub const APPLY: &str = "Apply";
    pub const REMOVE_LINK: &str = "Remove link";
}

pub mod personal {
    pub const TITLE: &str = "Personal Information";
    pub const LINKS: &str = "Links";
    pub const LINKS_HINT: &str = "Add up to 5: LinkedIn, a portfolio, or the profile your field looks at, such as GitHub, Behance, or Google Scholar.";
    pub const ADD_LINK: &str = "Add link";
    pub const LINKS_FULL: &str = "5 links added";
    pub const PLATFORM: &str = "Platform";
    pub const URL_PLACEHOLDER: &str = "yourname.com";
    pub const HANDLE_PLACEHOLDER: &str = "yourname";
    pub const NOT_AN_ADDRESS: &str = "Enter a full address, such as yourname.com.";
    pub const PHONE_HINT: &str = "Optional. Many applications ask for it in their own field.";
    pub const PHOTO: &str = "Photo";
    pub const PHOTO_ADD: &str = "Add photo";
    pub const PHOTO_REPLACE: &str = "Replace";
    pub const PHOTO_REMOVE: &str = "Remove";
    pub const PHOTO_DROP: &str = "You can also paste an image, or drop one here.";
    pub const PHOTO_HINT: &str = "Optional. Common for applications in Indonesia; many ATS and US employers ignore or discourage photos. The text of your resume always stays fully readable to parsers.";
    pub const PHOTO_ERROR: &str = "That file could not be read as an image.";
    pub const PHOTO_PASTED: &str = "Photo added from the clipboard.";
    pub const PHOTO_SIZE: &str = "Photo size";
    pub const PHOTO_RADIUS: &str = "Corner radius";
    pub const PHOTO_ALIGN: &str = "Position";
    pub const PHOTO_PLACES: [&str; 3] = ["Top", "Center", "Bottom"];

    /// The label and the placeholder of a field of the header.
    pub fn field(key: &str) -> (&'static str, &'static str) {
        match key {
            "firstName" => ("First name", "John"),
            "lastName" => ("Last name", "Doe"),
            "jobTitle" => ("Job Title", "UX Engineer"),
            "email" => ("Email address", "john@acme.inc"),
            "phone" => ("Phone Number", "+62812345678"),
            "city" => ("City / State", "Pandeglang, Banten"),
            "country" => ("Country", "Indonesia"),
            _ => ("", ""),
        }
    }

    pub fn platform(id: &str, label: &'static str) -> &'static str {
        match id {
            "website" => "Website or portfolio",
            "other" => "Other link",
            _ => label,
        }
    }

    pub const GROUPS: [(&str, &[&str]); 6] = [
        ("General", &["linkedin", "website"]),
        (
            "Software and data",
            &["github", "gitlab", "stackoverflow", "kaggle", "huggingface"],
        ),
        (
            "Design and creative",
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
            "Writing and media",
            &["medium", "substack", "youtube", "instagram", "tiktok", "x"],
        ),
        (
            "Research and academia",
            &["scholar", "orcid", "researchgate"],
        ),
        ("Other", &["other"]),
    ];

    pub fn address(name: &str) -> String {
        format!("{name} address")
    }

    pub fn remove(name: &str) -> String {
        format!("Remove {name}")
    }
}

/// The words of one kind of section.
pub struct Section {
    pub title: &'static str,
    pub add: &'static str,
    pub empty: &'static str,
    pub empty_hint: &'static str,
    pub present: &'static str,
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
        SectionKind::Summary => section("Professional Summary", "", "", "", ""),
        SectionKind::Experience => section(
            "Professional Experience",
            "Professional Experience",
            "No experience yet",
            "Add your roles to build out your work history.",
            "I currently work here",
        ),
        SectionKind::Internship => section(
            "Internship",
            "Internship",
            "No internships yet",
            "Add internships to show early hands-on experience.",
            "I'm currently interning here",
        ),
        SectionKind::Projects => section(
            "Projects",
            "Project",
            "No projects yet",
            "Add side projects, open-source work, or things you've shipped.",
            "This is ongoing",
        ),
        SectionKind::Organizations => section(
            "Organization",
            "Organization Experience",
            "No organizations yet",
            "Add volunteer, student, or community roles here.",
            "I'm currently active here",
        ),
        SectionKind::Education => section(
            "Education",
            "Education",
            "No education yet",
            "Add your degrees, schools, and courses.",
            "I currently study here",
        ),
        SectionKind::Certifications => section(
            "Certifications",
            "Certification",
            "No certifications yet",
            "Add licenses and certifications you've earned.",
            "",
        ),
        SectionKind::Skills => section(
            "Skills",
            "Skill",
            "No skills yet",
            "Add the tools and technologies you work with.",
            "",
        ),
        SectionKind::Languages => section(
            "Languages",
            "Language",
            "No languages yet",
            "Add the languages you speak and your proficiency.",
            "",
        ),
        SectionKind::Custom => section(
            "Custom section",
            "Add entry",
            "No entries yet",
            "Add an entry to fill in this section.",
            "This is ongoing",
        ),
    }
}

/// The label and the placeholder of a field of an entry.
pub fn field(kind: SectionKind, key: &str) -> (&'static str, &'static str) {
    use SectionKind::{
        Certifications, Custom, Education, Experience, Internship, Languages, Organizations,
        Projects, Skills, Summary,
    };
    match (kind, key) {
        (Summary, _) => (
            "Professional Summary",
            "I'm a passionate UX engineer. Creating visually engaging...",
        ),
        (Experience, "title") => ("Job Title", "UX Engineer"),
        (Internship, "title") => ("Role", "Software Engineering Intern"),
        (Projects, "title") => ("Project name", "pg-jobs"),
        (Projects, "company") => ("Role", "Maintainer"),
        (Projects, "website") => ("Project URL", "github.com/you/project"),
        (_, "company") => ("Company", "Acme Inc."),
        (Education, "location") => ("Location", "Boston, MA"),
        (_, "location") => ("Location", "San Francisco, CA"),
        (_, "companyContext") => (
            "Company Context",
            "B2B payments platform serving 2M merchants",
        ),
        (_, "website") => ("Company Website", "acme.com"),
        (Experience, "description") => ("Summary", "Creating real-time application that...."),
        (Internship, "description") => ("Summary", "Built internal tooling that...."),
        (Projects, "description") => (
            "Description",
            "What it does, what you built, the impact....",
        ),
        (Organizations, "role") => ("Role", "Head of Public Relations"),
        (Organizations, "organization") => ("Organization", "Student Executive Board"),
        (Organizations, "description") => ("Summary", "Organized events that...."),
        (Education, "institution") => ("Institution", "State University"),
        (Education, "degree") => ("Degree", "B.Sc. Computer Science"),
        (Education, _) => ("Details", "Graduated with honors. Relevant coursework…"),
        (Certifications, "name") => ("Name", "AWS Certified Solutions Architect"),
        (Certifications, "issuer") => ("Issuer", "Amazon Web Services"),
        (Certifications, _) => ("Certificate URL", "acme.com/cert"),
        (Skills, _) => ("Skill", "TypeScript"),
        (Languages, _) => ("Language", "English"),
        (Custom, "title") => ("Title", "Entry title"),
        (Custom, "subtitle") => ("Subtitle", "Entry subtitle"),
        (Custom, "body") => ("Content", "Write the section content…"),
        (Custom, _) => ("Description", "Add details…"),
        _ => ("", ""),
    }
}

pub const fn remove(kind: SectionKind) -> &'static str {
    match kind {
        SectionKind::Skills => "Remove skill",
        SectionKind::Languages => "Remove language",
        SectionKind::Custom => "Remove entry",
        _ => "Remove",
    }
}

pub mod dates {
    pub const START: &str = "Start Date";
    pub const START_PLACEHOLDER: &str = "Start date";
    pub const END: &str = "End Date";
    pub const END_PLACEHOLDER: &str = "End date";
    /// The stored value of an end date that is still open.
    pub const PRESENT: &str = "Present";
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

pub const REORDER_SECTION: &str = "Reorder section";

/// The name of the grip of an entry.
pub const fn reorder(kind: SectionKind) -> &'static str {
    match kind {
        SectionKind::Skills => "Reorder skill",
        SectionKind::Languages => "Reorder language",
        _ => "Reorder certification",
    }
}

pub mod custom {
    /// What a section without a name shows.
    pub const BLANK: &str = "Custom section";
    pub const VARIANTS: [&str; 2] = ["Text", "List"];
    pub const MENU: &str = "Section options";
    pub const RENAME: &str = "Rename";
    pub const DELETE: &str = "Delete";
    pub const ADD_TITLE: &str = "Add a section";
    pub const ADD_HINT: &str = "Name your new section. You can rename it later.";
    pub const RENAME_TITLE: &str = "Rename section";
    pub const RENAME_HINT: &str = "Give this section a new name.";
    pub const NAME: &str = "Section name";
    pub const NAME_PLACEHOLDER: &str = "Name this section";
    pub const CANCEL: &str = "Cancel";
    pub const REQUIRED: &str = "Enter a section name.";
    pub const SAVE: &str = "Save";
}

pub mod styling {
    pub const GENERAL: &str = "General";
    pub const GENERAL_HINT: &str = "The language of headings and dates, and the contact icons.";
    pub const LANGUAGE: &str = "Document language";
    pub const ICONS: &str = "Show contact icons";
    pub const TYPOGRAPHY: &str = "Typography";
    pub const TYPOGRAPHY_HINT: &str = "The typeface, and how large each kind of text is.";
    pub const RESET_TYPOGRAPHY: &str = "Reset typography";
    pub const FONT: &str = "Font";
    pub const DEFAULT: &str = "Default";
    pub const FONT_GROUPS: [(&str, &str); 3] =
        [("sans", "Sans"), ("serif", "Serif"), ("mono", "Mono")];
    pub const NAME_SIZE: &str = "Name size";
    pub const TITLE_SIZE: &str = "Heading size";
    pub const BODY_SIZE: &str = "Body size";
    pub const SPACING: &str = "Spacing";
    pub const SPACING_HINT: &str =
        "The room between sections, lines, and letters. Tighten it to fit more on a page.";
    pub const RESET_SPACING: &str = "Reset spacing";
    pub const DENSITY: &str = "Density";
    pub const DENSITIES: [&str; 3] = ["Compact", "Balanced", "Airy"];
    pub const SECTIONS: &str = "Between sections";
    pub const LINES: &str = "Between lines";
    pub const LETTERS: &str = "Between letters";
    pub const LABELS: &str = "Contact labels";
    pub const LABELS_HINT: &str =
        "Show a short word in place of a long address. The link still opens the full address.";
    pub const RESET_LABELS: &str = "Reset contact labels";
    pub const LABELS_EMPTY: &str = "Add an email or a link in Personal Information first.";
    pub const EMAIL: &str = "Email";
    pub const LABELS_WARNING: &str = "Labels hide the address from ATS";
    pub const LABELS_WARNING_BODY: &str = "Most applicant tracking systems read only the text on the page, not the link behind it. The plain text download always shows the full address.";
    pub const LABELS_EMAIL_WARNING: &str =
        "Recruiters also copy your email from the text, so keep it visible if you can.";
    pub const COLORS: &str = "Colors";
    pub const COLORS_HINT: &str = "Color the name, headings, lines, and links. Every color keeps AA contrast on white or better.";
    pub const RESET_COLORS: &str = "Reset colors";
    /// The parts that take a color, with their names.
    pub const PARTS: [(&str, &str); 4] = [
        ("name", "Name"),
        ("heading", "Section headings"),
        ("rule", "Lines"),
        ("link", "Links"),
    ];
    pub const TEMPLATE_COLOR: &str = "Template color";
    pub const HEX: &str = "Custom color";
    pub const HEX_PLACEHOLDER: &str = "#rrggbb";
    pub const HEX_INVALID: &str = "Use a hex color, such as #1d4ed8.";

    pub fn too_light(ratio: f64, floor: f64) -> String {
        let ratio = tenths(ratio);
        format!("Too light to read: {ratio}:1. Pick a darker color, {floor}:1 or more.")
    }

    pub fn contrast(level: &str, ratio: f64) -> String {
        format!("{level} {}:1", tenths(ratio))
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
    pub const PASTED: &str = "Pasted resume";
    pub const DOWNLOAD: &str = "Download";
    pub const DOWNLOAD_HINT: &str = "Get a file to send with your applications.";
    pub const BACKUP: &str = "Backup";
    pub const BACKUP_HINT: &str = "Keep a copy as JSON or YAML, or edit it in another app.";
    pub const COPY: &str = "Copy";
    pub const COPIED: &str = "Copied to clipboard";
    pub const IMPORT: &str = "Import resume";
    pub const IMPORT_HINT: &str = "Bring in a PDF resume, or restore a JSON or YAML backup.";
    pub const OR: &str = "or";
    pub const PASTE: &str = "Paste JSON or YAML";
    pub const PASTE_HINT: &str = "Paste a resume that Lanjut copied as JSON or YAML. You can fix it here before you import it.";
    pub const PASTE_LABEL: &str = "Resume as JSON or YAML";
    pub const PASTE_HERE: &str = "Paste here";
    pub const PASTE_READY: &str = "Ready to import";
    pub const PASTE_IMPORT: &str = "Import";
    pub const PASTE_REPLACE: &str = "Replace this resume";
    pub const PASTE_CREATE: &str = "Create a new resume";
    pub const PASTE_SCHEMA: &str = "This text does not match a Lanjut resume";
    pub const IMPORTED: &str = "Resume imported";

    pub fn paste_syntax(format: &str) -> String {
        format!("This {format} has a syntax error")
    }

    pub fn more_problems(count: usize) -> String {
        let s = if count == 1 { "" } else { "s" };
        format!("And {count} more problem{s}")
    }

    pub const REPLACE_PROMPT: &str =
        "This resume already has content. Replace it, or keep it and create a new one?";
    pub const REPLACE: &str = "Replace this one";
    pub const CREATE_NEW: &str = "Create new";
}

pub mod tabs {
    pub const RENAME_FAILED: &str = "The new name was not saved, so the old one stays.";
    pub const ADD: &str = "Open or create a resume";
    pub const NEW: &str = "New resume";
    pub const SEARCH: &str = "Search resumes";
    pub const OPEN: &str = "Open";
    pub const RENAME: &str = "Rename";
    pub const DUPLICATE: &str = "Duplicate";
    pub const LEFT: &str = "Move left";
    pub const RIGHT: &str = "Move right";
    pub const CLOSE: &str = "Close";
    pub const DELETE: &str = "Delete";

    pub fn close(title: &str) -> String {
        format!("Close {title}")
    }

    pub fn edited(when: &str) -> String {
        format!("Last edited {when}")
    }

    pub fn no_match(query: &str) -> String {
        format!("No resume matches \"{query}\".")
    }
}

pub mod readiness {
    use super::Check;

    pub const READY: &str = "Ready to send";
    pub const TITLE: &str = "What your resume still needs";
    pub const HINT: &str = "An item counts once it holds your own words, not the sample's.";
    pub const READY_HINT: &str =
        "Every item holds your own words. Download your resume from the Document tab.";
    pub const COMPLETE: &str = "Complete";
    pub const NEEDS_WORK: &str = "Needs work";

    pub const fn check(check: Check) -> &'static str {
        match check {
            Check::Name => "Add your name",
            Check::JobTitle => "Add a job title",
            Check::Email => "Add an email address",
            Check::Location => "Add your city or country",
            Check::Summary => "Write a summary of 15 words or more",
            Check::Experience => "Add a job with a start date",
            Check::Bullets => "Write 3 bullet points about your work",
            Check::Education => "Add your education",
            Check::Skills => "List 5 skills",
            Check::ContactLabels => "Show your full addresses: a contact label hides them from ATS",
        }
    }
}

pub mod leftovers {
    pub fn button(count: usize) -> String {
        format!("Unplaced text ({count})")
    }

    pub const TITLE: &str = "Text we couldn't place";
    pub const DESCRIPTION: &str =
        "The import couldn't fit these into a section. Copy anything worth keeping, then dismiss.";
    pub const COPY: &str = "Copy";
    pub const COPIED: &str = "Copied";
    pub const CLOSE: &str = "Close";
    pub const DISMISS: &str = "Dismiss all";
    pub const NOT_KEPT: &str = "The unplaced text was not saved";
}
