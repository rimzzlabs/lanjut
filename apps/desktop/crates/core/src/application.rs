//! The job tracker's model: one application per job. It mirrors
//! `packages/resume/src/application.ts`, the form rules of
//! `apps/web/src/lib/forms/application.ts`, and the tracker's filter.
//!
//! An application is stored as JSON inside its profile. This is a typed view of
//! it that keeps every field it does not know.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::backup::Profile;
use crate::letter::Letter;
use crate::model::{Extra, new_id, now_iso};
use crate::search::searchable;
use crate::text::{is_js_space, js_len, js_trim};

pub const TEXT_MAX: usize = 120;
pub const POSTING_MAX: usize = 20_000;
pub const NOTES_MAX: usize = 4_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    #[default]
    Saved,
    Applied,
    Interview,
    Offer,
    Rejected,
}

impl Stage {
    /// The stages in the order a search moves through them.
    pub const ALL: [Self; 5] = [
        Self::Saved,
        Self::Applied,
        Self::Interview,
        Self::Offer,
        Self::Rejected,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Saved => "saved",
            Self::Applied => "applied",
            Self::Interview => "interview",
            Self::Offer => "offer",
            Self::Rejected => "rejected",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stage| stage.id() == id)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Application {
    pub id: String,
    /// The profile it belongs to.
    pub profile_id: String,
    pub company: String,
    pub role: String,
    pub stage: Stage,
    /// The linked résumé. It can name a résumé that was deleted later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume_id: Option<String>,
    /// The cover letter for this job. Like the résumé, it can be gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posting_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portal_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_url: Option<String>,
    pub posting_text: String,
    pub notes: String,
    /// Set when the stage first leaves `saved`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_changed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Application {
    pub fn new(profile_id: &str) -> Self {
        let now = now_iso();
        Self {
            id: new_id(),
            profile_id: profile_id.into(),
            company: String::new(),
            role: String::new(),
            stage: Stage::Saved,
            resume_id: None,
            letter_id: None,
            posting_url: None,
            portal_url: None,
            company_url: None,
            posting_text: String::new(),
            notes: String::new(),
            applied_at: None,
            stage_changed_at: None,
            revision: None,
            created_at: now.clone(),
            updated_at: now,
            extra: Extra::new(),
        }
    }

    /// Reads a stored application, or nothing when it has another shape, such
    /// as a stage from a newer version. The stored JSON stays as it is.
    pub fn read(value: &Value) -> Option<Self> {
        serde_json::from_value(value.clone()).ok()
    }

    pub fn to_value(&self) -> Value {
        // Only strings, numbers, and JSON values go in, so this cannot fail.
        serde_json::to_value(self).unwrap_or_default()
    }

    /// Moves to a stage and dates the move, and dates the application the
    /// first time it is sent. The same stage changes nothing.
    pub fn set_stage(&mut self, stage: Stage, now: &str) {
        if self.stage == stage {
            return;
        }
        if stage != Stage::Saved && self.applied_at.is_none() {
            self.applied_at = Some(now.into());
        }
        self.stage = stage;
        self.stage_changed_at = Some(now.into());
        self.updated_at = now.into();
    }

    /// When the application reached its current stage.
    pub fn stage_since(&self) -> &str {
        self.stage_changed_at.as_deref().unwrap_or(&self.created_at)
    }

    /// The host of the company website, when it is a web address.
    pub fn company_host(&self) -> Option<String> {
        let address = url::Url::parse(self.company_url.as_deref()?).ok()?;
        address.host_str().map(Into::into)
    }

    /// The letter that stands for a company with no icon.
    pub fn company_initial(&self) -> String {
        js_trim(&self.company)
            .chars()
            .next()
            .map_or_else(|| "?".into(), |first| first.to_uppercase().collect())
    }
}

/// The applications of a profile that this version can read, the newest
/// change first.
pub fn applications_of(profile: &Profile) -> Vec<Application> {
    let mut found: Vec<_> = profile
        .applications
        .iter()
        .filter_map(Application::read)
        .collect();
    found.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    found
}

/// The applications of one stage, or of every stage, whose role or company
/// holds the query, whatever its case and its accents.
pub fn filtered<'a>(
    applications: &'a [Application],
    stage: Option<Stage>,
    query: &str,
) -> Vec<&'a Application> {
    let query = searchable(js_trim(query));
    let holds = |item: &Application| {
        searchable(&format!("{} {}", item.role, item.company)).contains(&query)
    };
    applications
        .iter()
        .filter(|item| stage.is_none_or(|stage| item.stage == stage))
        .filter(|item| query.is_empty() || holds(item))
        .collect()
}

/// How many applications are at a stage.
pub fn count_at(applications: &[Application], stage: Stage) -> usize {
    applications
        .iter()
        .filter(|item| item.stage == stage)
        .count()
}

// --- The form ---------------------------------------------------------------

/// The values of the application form. A link holds the address without its
/// `https://`, which the field shows as a fixed prefix.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationForm {
    pub company: String,
    pub role: String,
    pub stage: Stage,
    pub resume_id: Option<String>,
    /// The cover letter that went with it. One that was deleted leaves its id.
    pub letter_id: Option<String>,
    pub posting_url: String,
    pub portal_url: String,
    pub company_url: String,
    pub posting_text: String,
    pub notes: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormField {
    Company,
    Role,
    PostingUrl,
    PortalUrl,
    CompanyUrl,
    PostingText,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormProblem {
    Required,
    /// Longer than this many characters.
    TooLong(usize),
    NotWebAddress,
}

/// The address with no `http://` or `https://`.
pub fn without_scheme(value: &str) -> &str {
    let value = js_trim(value);
    ["https://", "http://"]
        .into_iter()
        .find_map(|scheme| {
            let start = value.get(..scheme.len())?;
            start
                .eq_ignore_ascii_case(scheme)
                .then(|| &value[scheme.len()..])
        })
        .unwrap_or(value)
}

/// The stored link: `https://` and the address, or nothing.
pub fn stored_link(value: &str) -> Option<String> {
    let address = without_scheme(value);
    (!address.is_empty()).then(|| format!("https://{address}"))
}

fn is_link_or_empty(value: &str) -> bool {
    stored_link(value).is_none_or(|link| url::Url::parse(&link).is_ok())
}

impl ApplicationForm {
    pub fn of(application: &Application) -> Self {
        let link = |url: &Option<String>| -> String {
            without_scheme(url.as_deref().unwrap_or("")).into()
        };
        Self {
            company: application.company.clone(),
            role: application.role.clone(),
            stage: application.stage,
            resume_id: application.resume_id.clone(),
            letter_id: application.letter_id.clone(),
            posting_url: link(&application.posting_url),
            portal_url: link(&application.portal_url),
            company_url: link(&application.company_url),
            posting_text: application.posting_text.clone(),
            notes: application.notes.clone(),
        }
    }

    /// Whether it has a role and a company. The web form saves by itself only
    /// from there on.
    pub fn has_name(&self) -> bool {
        !js_trim(&self.role).is_empty() && !js_trim(&self.company).is_empty()
    }

    pub fn problems(&self) -> Vec<(FormField, FormProblem)> {
        let name = |text: &str| {
            let length = js_len(js_trim(text));
            match length {
                0 => Some(FormProblem::Required),
                _ if length > TEXT_MAX => Some(FormProblem::TooLong(TEXT_MAX)),
                _ => None,
            }
        };
        let long = |text: &str, limit: usize| {
            (js_len(text) > limit).then_some(FormProblem::TooLong(limit))
        };
        let link = |text: &str| (!is_link_or_empty(text)).then_some(FormProblem::NotWebAddress);
        [
            (FormField::Company, name(&self.company)),
            (FormField::Role, name(&self.role)),
            (FormField::PostingUrl, link(&self.posting_url)),
            (FormField::PortalUrl, link(&self.portal_url)),
            (FormField::CompanyUrl, link(&self.company_url)),
            (
                FormField::PostingText,
                long(&self.posting_text, POSTING_MAX),
            ),
            (FormField::Notes, long(&self.notes, NOTES_MAX)),
        ]
        .into_iter()
        .filter_map(|(field, problem)| Some((field, problem?)))
        .collect()
    }

    /// Links another résumé, or none. A letter belongs to one résumé, so the
    /// letter of another one was not sent with this job, and its link goes.
    pub fn link_resume(&mut self, resume_id: Option<String>, letters: &[Letter]) {
        let stays = letters.iter().any(|letter| {
            Some(&letter.id) == self.letter_id.as_ref()
                && Some(&letter.resume_id) == resume_id.as_ref()
        });
        if !stays {
            self.letter_id = None;
        }
        self.resume_id = resume_id;
    }

    /// Writes the form into the application that it edits.
    pub fn apply(&self, application: &mut Application, now: &str) {
        application.company = js_trim(&self.company).into();
        application.role = js_trim(&self.role).into();
        application.resume_id.clone_from(&self.resume_id);
        application.letter_id.clone_from(&self.letter_id);
        application.posting_url = stored_link(&self.posting_url);
        application.portal_url = stored_link(&self.portal_url);
        application.company_url = stored_link(&self.company_url);
        application.posting_text.clone_from(&self.posting_text);
        application.notes.clone_from(&self.notes);
        application.updated_at = now.into();
        application.set_stage(self.stage, now);
    }
}

/// Whether an address is one that a browser opens. A file can hold any text.
pub fn is_web_address(address: &str) -> bool {
    url::Url::parse(address).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

/// Whether a posting holds anything to compare a résumé with.
pub fn has_posting(posting: &str) -> bool {
    posting.chars().any(|c| !is_js_space(c))
}
