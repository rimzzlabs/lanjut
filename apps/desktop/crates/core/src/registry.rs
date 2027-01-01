//! The closed set of section types and the fields of each one. It mirrors
//! `packages/resume/src/schema-registry.ts`.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldKind {
    Plain,
    Rich,
}

#[derive(Clone, Copy, Debug)]
pub struct FieldSchema {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: FieldKind,
    pub placeholder: &'static str,
}

const fn plain(key: &'static str, label: &'static str, placeholder: &'static str) -> FieldSchema {
    FieldSchema {
        key,
        label,
        kind: FieldKind::Plain,
        placeholder,
    }
}

const fn rich(key: &'static str, label: &'static str) -> FieldSchema {
    FieldSchema {
        key,
        label,
        kind: FieldKind::Rich,
        placeholder: "",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionKind {
    Summary,
    Experience,
    Internship,
    Projects,
    Organizations,
    Education,
    Certifications,
    Skills,
    Languages,
    Custom,
}

/// Every type in the canonical reading order.
pub const CANONICAL_ORDER: [SectionKind; 10] = [
    SectionKind::Summary,
    SectionKind::Experience,
    SectionKind::Internship,
    SectionKind::Projects,
    SectionKind::Organizations,
    SectionKind::Education,
    SectionKind::Certifications,
    SectionKind::Skills,
    SectionKind::Languages,
    SectionKind::Custom,
];

pub const HEADER_FIELDS: &[FieldSchema] = &[
    plain("firstName", "First name", "John"),
    plain("lastName", "Last name", "Doe"),
    plain("jobTitle", "Job title", "Software Engineer"),
    plain("email", "Email", "john@doe.dev"),
    plain("phone", "Phone", "+1 555 010 1234"),
    plain("city", "City", "San Francisco"),
    plain("province", "Province", "California"),
    plain("country", "Country", "United States"),
];

const BODY: &[FieldSchema] = &[rich("body", "Body")];
const SUMMARY: &[FieldSchema] = &[rich("body", "Summary")];

const EXPERIENCE: &[FieldSchema] = &[
    plain("title", "Job title", "Senior Engineer"),
    plain("company", "Company", "Acme Inc."),
    plain("location", "Location", "San Francisco, CA"),
    plain(
        "companyContext",
        "Company context",
        "B2B payments platform serving 2M merchants",
    ),
    plain("website", "Company website", "acme.com"),
    plain("startDate", "Start date", "Jan 2023"),
    plain("endDate", "End date", "Present"),
    rich("description", "Description"),
];

const INTERNSHIP: &[FieldSchema] = &[
    plain("title", "Role", "Software Engineering Intern"),
    plain("company", "Company", "Acme Inc."),
    plain("location", "Location", "San Francisco, CA"),
    plain(
        "companyContext",
        "Company context",
        "B2B payments platform serving 2M merchants",
    ),
    plain("website", "Company website", "acme.com"),
    plain("startDate", "Start date", "Jan 2023"),
    plain("endDate", "End date", "Present"),
    rich("description", "Description"),
];

const PROJECTS: &[FieldSchema] = &[
    plain("title", "Project name", "pg-jobs"),
    plain("company", "Role", "Maintainer"),
    plain("website", "Project URL", "github.com/you/project"),
    plain("startDate", "Start date", "Jan 2023"),
    plain("endDate", "End date", "Present"),
    rich("description", "Description"),
];

const ORGANIZATIONS: &[FieldSchema] = &[
    plain("role", "Role", "Head of Public Relations"),
    plain("organization", "Organization", "Student Executive Board"),
    plain("startDate", "Start date", "Jan 2023"),
    plain("endDate", "End date", "Present"),
    rich("description", "Description"),
];

const EDUCATION: &[FieldSchema] = &[
    plain("institution", "Institution", "State University"),
    plain("degree", "Degree", "B.Sc. Computer Science"),
    plain("location", "Location", "Boston, MA"),
    plain("startDate", "Start date", "2016"),
    plain("endDate", "End date", "2020"),
    rich("details", "Details"),
];

const SKILLS: &[FieldSchema] = &[
    plain("name", "Skill", "TypeScript"),
    plain("level", "Proficiency", "Advanced"),
];

const CERTIFICATIONS: &[FieldSchema] = &[
    plain("name", "Name", "AWS Certified Solutions Architect"),
    plain("issuer", "Issuer", "Amazon Web Services"),
    plain("url", "Certificate URL", "https://…"),
];

const LANGUAGES: &[FieldSchema] = &[
    plain("name", "Language", "English"),
    plain("level", "Proficiency", "Fluent"),
];

/// The fields of each entry of a `list` custom section.
pub const CUSTOM_LIST_FIELDS: &[FieldSchema] = &[
    plain("title", "Title", "Award name"),
    plain("subtitle", "Subtitle", "Issuer or place"),
    plain("startDate", "Start date", "Jan 2023"),
    plain("endDate", "End date", "Present"),
    rich("description", "Description"),
];

impl SectionKind {
    pub fn parse(id: &str) -> Option<Self> {
        CANONICAL_ORDER.into_iter().find(|kind| kind.id() == id)
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::Experience => "experience",
            Self::Internship => "internship",
            Self::Projects => "projects",
            Self::Organizations => "organizations",
            Self::Education => "education",
            Self::Certifications => "certifications",
            Self::Skills => "skills",
            Self::Languages => "languages",
            Self::Custom => "custom",
        }
    }

    pub const fn default_title(self) -> &'static str {
        match self {
            Self::Summary => "Summary",
            Self::Experience => "Experience",
            Self::Internship => "Internship",
            Self::Projects => "Projects",
            Self::Organizations => "Organizations",
            Self::Education => "Education",
            Self::Certifications => "Certifications",
            Self::Skills => "Skills",
            Self::Languages => "Languages",
            Self::Custom => "Custom Section",
        }
    }

    /// The fields of an entry. A `list` custom section has its own set.
    pub const fn fields(self) -> &'static [FieldSchema] {
        match self {
            Self::Summary => SUMMARY,
            Self::Experience => EXPERIENCE,
            Self::Internship => INTERNSHIP,
            Self::Projects => PROJECTS,
            Self::Organizations => ORGANIZATIONS,
            Self::Education => EDUCATION,
            Self::Certifications => CERTIFICATIONS,
            Self::Skills => SKILLS,
            Self::Languages => LANGUAGES,
            Self::Custom => BODY,
        }
    }

    /// Skills and Languages print as a grid, with a column count and a
    /// switch for the proficiency.
    pub const fn is_grid(self) -> bool {
        matches!(self, Self::Skills | Self::Languages)
    }
}
