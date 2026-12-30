//! The job tracker, the keyword match, and the written backup, against the web
//! code's own output.

mod common;

use common::{Folder, lines, matches_hash, read, resumes, text};
use lanjut_core::application::{
    Application, ApplicationForm, FormField, FormProblem, Stage, applications_of, filtered,
};
use lanjut_core::backup::{Profile, ProfileBackup, parse_backup};
use lanjut_core::backup_plan::{ProfileAction, plan_import};
use lanjut_core::backup_write::to_backup;
use lanjut_core::export_text::to_text;
use lanjut_core::job_match::{ApplicationMatch, match_application, match_posting};
use lanjut_core::model::{Header, Resume, empty_rich};
use lanjut_core::store::{Library, SaveError, Store};
use serde_json::{Value, json};

const NOW: &str = "2026-12-28T10:00:00.000Z";
const LATER: &str = "2026-12-29T10:00:00.000Z";

fn profile(id: &str) -> Profile {
    Profile {
        id: id.into(),
        name: "Work".into(),
        header: Header::empty(),
        summary: empty_rich(),
        applications: Vec::new(),
        created_at: NOW.into(),
        updated_at: NOW.into(),
        extra: serde_json::Map::new(),
    }
}

#[test]
fn a_posting_matches_as_in_the_web_app() {
    for case in lines("match") {
        let report = match_posting(text(&case, "posting"), text(&case, "text"));
        assert_eq!(json!(report), case["report"], "{}", case["posting"]);
    }
}

#[test]
fn every_sample_matches_the_next_one_as_in_the_web_app() {
    let resumes = resumes();
    let cases = lines("match-samples");
    assert_eq!(cases.len(), resumes.len());
    for (index, case) in cases.iter().enumerate() {
        let (name, resume) = &resumes[index];
        let (other, posting) = &resumes[(index + 1) % resumes.len()];
        assert_eq!(
            (text(case, "name"), text(case, "other")),
            (&**name, &**other)
        );
        let report = match_posting(&to_text(posting), &to_text(resume)).unwrap();
        assert_eq!(json!(report.score), case["score"], "{name}");
        let written = serde_json::to_string(&report).unwrap();
        let file = format!("{name}.json");
        assert!(
            matches_hash("match", &file, &written, text(case, "hash")),
            "{name}"
        );
    }
}

#[test]
fn a_match_says_what_is_missing() {
    let resume = Resume::blank("Empty");
    let matched = |id, resume, posting| match_application(id, resume, posting);
    assert_eq!(matched(None, None, "Rust"), ApplicationMatch::NoResume);
    assert_eq!(
        matched(Some("x"), None, "Rust"),
        ApplicationMatch::ResumeGone
    );
    let with = |posting| matched(Some("x"), Some(&resume), posting);
    assert_eq!(with(" \n"), ApplicationMatch::NoPosting);
    assert_eq!(with("the and of"), ApplicationMatch::NoWords);
    assert!(matches!(with("Rust"), ApplicationMatch::Report(report) if report.score == 0));
}

#[test]
fn a_stage_is_dated_as_in_the_web_app() {
    let mut job = Application::new("p");
    let created = job.created_at.clone();
    job.set_stage(Stage::Saved, NOW);
    assert_eq!((job.stage_since(), &job.applied_at), (&*created, &None));
    job.set_stage(Stage::Applied, NOW);
    assert_eq!(
        (job.stage_since(), job.applied_at.as_deref()),
        (NOW, Some(NOW))
    );
    job.set_stage(Stage::Interview, LATER);
    assert_eq!(
        (job.stage_since(), job.applied_at.as_deref()),
        (LATER, Some(NOW))
    );
}

#[test]
fn an_application_keeps_the_fields_it_does_not_know() {
    let value = json!({
        "id": "a", "profileId": "p", "company": "C", "role": "R", "stage": "offer",
        "postingText": "", "notes": "", "createdAt": NOW, "updatedAt": NOW,
        "future": { "deep": [1, null] }
    });
    assert_eq!(Application::read(&value).unwrap().to_value(), value);
    let mut newer = value;
    newer["stage"] = "ghosted".into();
    assert_eq!(Application::read(&newer), None);
}

#[test]
fn the_filter_reads_the_role_and_the_company() {
    let job = |role: &str, company: &str, stage| Application {
        role: role.into(),
        company: company.into(),
        stage,
        ..Application::new("p")
    };
    let jobs = [
        job("Engineer", "Acme", Stage::Saved),
        job("Designer", "Ångström", Stage::Offer),
    ];
    let found = |stage, query| filtered(&jobs, stage, query).len();
    assert_eq!(found(None, " "), 2);
    assert_eq!(found(None, " engineer ACME "), 1);
    assert_eq!(found(None, "ÅNG"), 1);
    assert_eq!(found(None, "angstrom"), 1);
    assert_eq!(found(Some(Stage::Offer), "acme"), 0);
}

#[test]
fn the_form_checks_and_stores_what_the_web_form_does() {
    let mut form = ApplicationForm {
        company: " Acme ".into(),
        role: "x".repeat(121),
        posting_url: " HTTPS://acme.com/a b".into(),
        portal_url: "http://".into(),
        company_url: "not an address".into(),
        notes: "n".repeat(4001),
        ..ApplicationForm::default()
    };
    assert_eq!(
        form.problems(),
        [
            (FormField::Role, FormProblem::TooLong(120)),
            (FormField::CompanyUrl, FormProblem::NotWebAddress),
            (FormField::Notes, FormProblem::TooLong(4000)),
        ]
    );
    form.company_url = "www.acme.com/x".into();
    form.stage = Stage::Applied;
    let mut job = Application::new("p");
    form.apply(&mut job, NOW);
    assert_eq!(job.company, "Acme");
    assert_eq!(job.posting_url.as_deref(), Some("https://acme.com/a b"));
    assert_eq!(job.portal_url, None);
    assert_eq!(job.company_host().as_deref(), Some("www.acme.com"));
    assert_eq!(job.applied_at.as_deref(), Some(NOW));
    assert_eq!(ApplicationForm::of(&job).company_url, "www.acme.com/x");
}

#[test]
fn an_application_is_saved_once_for_each_revision() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let owner = profile("p");
    let job = Application::new("p");
    let first = store.save_application(&owner, &job, None).unwrap();
    assert_eq!(first.revision, Some(1));
    let again = store.save_application(&owner, &job, None);
    assert!(matches!(again, Err(SaveError::Conflict)));
    let second = store.save_application(&owner, &first, Some(1)).unwrap();
    assert_eq!(second.revision, Some(2));
    let late = store.save_application(&owner, &first, Some(1));
    assert!(matches!(late, Err(SaveError::Conflict)));

    // The details of the profile are written apart from its applications.
    let mut details = store.load().unwrap().profiles.remove(0);
    details.name = "New".into();
    details.applications.clear();
    let saved = store.save_profile(&details, Some(0)).unwrap();
    assert_eq!((saved.name.as_str(), saved.applications.len()), ("New", 1));
    let late = store.save_profile(&details, Some(0));
    assert!(matches!(late, Err(SaveError::Conflict)));

    store.delete_application("p", &job.id).unwrap();
    store.delete_application("p", &job.id).unwrap();
    let gone = store.save_application(&owner, &second, Some(2));
    assert!(matches!(gone, Err(SaveError::Conflict)));
    assert!(store.load().unwrap().profiles[0].applications.is_empty());
}

#[test]
fn a_removed_profile_hands_over_all_it_holds() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let (from, to) = (profile("from"), profile("to"));
    store.save_profile(&to, None).unwrap();
    let mut job = Application::new("from");
    job.extra.insert("future".into(), 1.into());
    store.save_application(&from, &job, None).unwrap();
    let mut resume = Resume::blank("Mine");
    resume.profile_id = Some("from".into());
    resume.revision = Some(store.save_resume(&resume, None).unwrap());
    let missing = store.remove_profile("from", "nowhere", &[]);
    assert!(missing.is_err());
    assert_eq!(store.load().unwrap().profiles.len(), 2);

    store
        .remove_profile("from", "to", &[resume.clone()])
        .unwrap();
    let library = store.load().unwrap();
    assert_eq!(library.profiles.len(), 1);
    let moved = applications_of(&library.profiles[0]).remove(0);
    assert_eq!((moved.profile_id.as_str(), moved.revision), ("to", Some(2)));
    assert_eq!(moved.updated_at, job.updated_at);
    assert_eq!(moved.extra["future"], 1);
    assert_eq!(library.resumes[0].profile_id.as_deref(), Some("to"));
    assert_eq!(library.resumes[0].updated_at, resume.updated_at);
}

fn web_backups(case: &Value) -> Vec<ProfileBackup> {
    case["backups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let mut profile = item["profile"].clone();
            profile["applications"] = item["applications"].clone();
            ProfileBackup {
                profile: serde_json::from_value(profile).unwrap(),
                resumes: serde_json::from_value(item["resumes"].clone()).unwrap(),
                letters: serde_json::from_value(item["letters"].clone()).unwrap(),
            }
        })
        .collect()
}

#[test]
fn a_backup_is_written_as_the_web_app_writes_it() {
    let case = lines("backup-write").remove(0);
    let file = to_backup(&web_backups(&case), text(&case, "at"));
    assert_eq!(file, text(&case, "file"));
    let read_back = parse_backup(&file).unwrap();
    assert_eq!(to_backup(&read_back, text(&case, "at")), file);
}

#[test]
fn a_plan_says_what_the_web_app_says() {
    let case = lines("backup-write").remove(0);
    let backups = parse_backup(text(&case, "file")).unwrap();
    for item in case["plans"].as_array().unwrap() {
        let local = &item["local"];
        let mut library = Library {
            profiles: local["profiles"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| serde_json::from_value(item.clone()).unwrap())
                .collect(),
            ..Library::default()
        };
        for stamp in local["resumes"].as_array().unwrap() {
            let mut resume = Resume::blank("");
            resume.id = text(stamp, "id").into();
            resume.updated_at = text(stamp, "updatedAt").into();
            library.resumes.push(resume.into());
        }
        for stamp in local["applications"].as_array().unwrap() {
            let mut job = Application::new("p-work");
            job.id = text(stamp, "id").into();
            job.updated_at = text(stamp, "updatedAt").into();
            library.profiles[0].applications.push(job.to_value());
        }
        for stamp in local["letters"].as_array().unwrap() {
            let mut letter = backups[0].letters[0].clone();
            letter.id = text(stamp, "id").into();
            letter.updated_at = text(stamp, "updatedAt").into();
            library.letters.push(letter);
        }
        let plans: Vec<_> = plan_import(&backups, &library)
            .iter()
            .map(|plan| {
                json!({
                    "action": match plan.action {
                        ProfileAction::Add => "add",
                        ProfileAction::Same => "same",
                        ProfileAction::Update => "update",
                        ProfileAction::Keep => "keep",
                    },
                    "add": plan.add.iter().map(|item| &item.id).collect::<Vec<_>>(),
                    "update": plan.update.iter().map(|item| &item.id).collect::<Vec<_>>(),
                    "keep": plan.keep,
                    "letters": plan.letters.iter().map(|item| &item.id).collect::<Vec<_>>(),
                    "applications": plan.applications.iter().map(|item| &item.id).collect::<Vec<_>>(),
                })
            })
            .collect();
        assert_eq!(Value::from(plans), item["plans"]);
    }
}

#[test]
fn a_restore_writes_what_its_plan_says_and_nothing_twice() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let backups = parse_backup(&read("tests/fixtures/backup-v4.json")).unwrap();
    // The application moved to another profile on this device since.
    let mut moved = applications_of(&backups[0].profile).remove(0);
    moved.updated_at = "2020-01-01T00:00:00.000Z".into();
    store
        .save_application(&profile("other"), &moved, None)
        .unwrap();

    let plans = plan_import(&backups, &store.load().unwrap());
    assert!(plans.iter().all(|plan| plan.changes_device()));
    assert_eq!(store.apply_import(&plans).unwrap(), []);
    let library = store.load().unwrap();
    assert_eq!((library.profiles.len(), library.resumes.len()), (3, 2));
    let held: Vec<_> = library.profiles.iter().flat_map(applications_of).collect();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].profile_id, backups[0].profile.id);

    let again = plan_import(&backups, &library);
    assert!(!again.iter().any(|plan| plan.changes_device()));
}
