//! The words of the job tracker.

use lanjut_core::application::Stage;

use super::profiles::plural;

pub const NEW: &str = "New application";
pub const EMPTY: &str = "No applications yet";
pub const EMPTY_BODY: &str =
    "Add a job to follow its stage and check your résumé against the posting.";
pub const ALL: &str = "All";
pub const STAGE: &str = "Stage";
pub const SEARCH: &str = "Search role or company";
pub const NONE_AT_STAGE: &str = "Nothing at this stage yet.";
pub const OPEN_POSTING: &str = "Open the job posting";
pub const OPEN_PORTAL: &str = "Open the application portal";
pub const NEW_HINT: &str = "Saves as you type, on this device only.";
pub const COMPANY: &str = "Company";
pub const COMPANY_HERE: &str = "Acme Corp";
pub const ROLE: &str = "Role";
pub const ROLE_HERE: &str = "Frontend Engineer";
pub const RESUME: &str = "Résumé sent";
pub const NO_RESUME: &str = "None yet";
pub const POSTING_URL: &str = "Job posting";
pub const POSTING_URL_HERE: &str = "company.com/careers/123";
pub const PORTAL_URL: &str = "Application portal";
pub const PORTAL_URL_HERE: &str = "jobs.company.com";
pub const COMPANY_URL: &str = "Company website";
pub const COMPANY_URL_HERE: &str = "company.com";
pub const POSTING: &str = "Job description";
pub const POSTING_HINT: &str = "Paste the posting here to see how well your résumé matches it.";
pub const NOTES: &str = "Notes";
pub const NOTES_HERE: &str = "Who you spoke to, what comes next, anything to remember.";
pub const LINKS: &str = "Links";
pub const COMPANY_REQUIRED: &str = "Enter the company name.";
pub const ROLE_REQUIRED: &str = "Enter the role.";
pub const NOT_A_LINK: &str = "Enter a link that starts with http:// or https://.";
pub const CONFLICT: &str =
    "Another window changed this application. The list shows the saved copy now.";
pub const SAVED: &str = "Application saved on this device";
pub const NOT_SAVED: &str = "Not saved: add a role and a company.";
pub const MATCH_BODY: &str = "The share of the posting’s keywords that your résumé holds. Words the posting repeats count more.";
pub const MATCH_NO_RESUME: &str = "Link a résumé to compare it with the posting.";
pub const MATCH_NO_POSTING: &str = "Paste the job description to compare it with your résumé.";
pub const MATCH_NO_WORDS: &str = "The posting has no keywords to compare yet.";
pub const MATCH_RESUME_GONE: &str = "The linked résumé was deleted.";
pub const MATCH_ALL: &str = "Your résumé holds every keyword of the posting.";
pub const DELETE: &str = "Delete";
pub const UNDO: &str = "Undo";
pub const LINK_DROPPED: &str =
    "A link is not a web address, so it was not saved. Everything else was.";

pub const fn stage(stage: Stage) -> &'static str {
    match stage {
        Stage::Saved => "Saved",
        Stage::Applied => "Applied",
        Stage::Interview => "Interview",
        Stage::Offer => "Offer",
        Stage::Rejected => "Rejected",
    }
}

pub const fn meaning(stage: Stage) -> &'static str {
    match stage {
        Stage::Saved => "Bookmarked. Not sent yet.",
        Stage::Applied => "Sent. Waiting for a reply.",
        Stage::Interview => "In talks: screening or interviews.",
        Stage::Offer => "They made you an offer.",
        Stage::Rejected => "Closed with no offer.",
    }
}

pub fn no_match(query: &str) -> String {
    format!("No application matches “{query}”.")
}

pub fn deleted(company: &str) -> String {
    format!("Deleted {company}.")
}

pub fn open_link(label: &str) -> String {
    format!("Open {label}")
}

pub fn since(stage: &str, date: &str) -> String {
    format!("{stage} · {date}")
}

pub fn open(role: &str, company: &str) -> String {
    format!("Open {role} at {company}")
}

pub fn progress(step: usize, stage: &str) -> String {
    format!("Stage {step} of 4: {stage}")
}

pub fn score(score: u8) -> String {
    format!("{score}% match")
}

pub fn missing(count: usize) -> String {
    format!("Missing ({count})")
}

pub fn matched(count: usize) -> String {
    format!("Found ({count})")
}

pub fn more(count: usize) -> String {
    format!("+{count} more")
}

/// Applications whose stage is from a newer version.
pub fn unknown(count: usize) -> String {
    let what = plural(
        count,
        "application has a stage",
        "applications have a stage",
    );
    format!(
        "{what} that this version does not know, so the list leaves it out. Nothing is lost on this device, but a new backup does not hold it."
    )
}
