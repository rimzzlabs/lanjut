//! Writes a profile backup (`lanjut-profile`, version 4), byte for byte as
//! `packages/resume/src/backup/profile-backup.ts` does.

use serde_json::{Map, Value, json};

use crate::application::Application;
use crate::backup::{FORMAT, NEWEST_VERSION, Profile, ProfileBackup};
use crate::interchange::{header_value, to_interchange};
use crate::letter::Letter;
use crate::markdown::to_markdown;
use crate::model::Resume;

/// The ending of a backup's file name, after the profile's name.
pub const EXTENSION: &str = ".lanjut.json";

type Photos<'a> = Vec<&'a str>;

/// The key of a photo. Each distinct photo is in the file once.
fn photo_key(photos: &Photos, photo: Option<&String>) -> Option<Value> {
    let index = photos
        .iter()
        .position(|known| Some(*known) == photo.map(String::as_str))?;
    Some(format!("p{index}").into())
}

fn put(out: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    if let Some(value) = value {
        out.insert(key.into(), value);
    }
}

/// A letter, inside the résumé that says whose it is.
fn letter_value(letter: &Letter) -> Value {
    let text = |value: &str| Some(Value::from(value));
    let maybe = |value: &Option<String>| value.clone().map(Value::from);
    let recipient = &letter.recipient;
    let mut out = Map::new();
    for (key, value) in [
        ("id", text(&letter.id)),
        ("createdAt", text(&letter.created_at)),
        ("updatedAt", text(&letter.updated_at)),
        ("title", text(&letter.title)),
        ("date", text(&letter.date)),
        (
            "recipient",
            Some(json!({
                "name": recipient.name,
                "role": recipient.role,
                "company": recipient.company,
                "address": recipient.address,
            })),
        ),
        ("subject", maybe(&letter.subject)),
        ("subjectRole", maybe(&letter.subject_role)),
        ("greeting", maybe(&letter.greeting)),
        (
            "body",
            letter
                .body
                .as_ref()
                .map(|body| to_markdown(Some(body)).into()),
        ),
        ("closing", maybe(&letter.closing)),
        ("signature", maybe(&letter.signature)),
    ] {
        put(&mut out, key, value);
    }
    out.into()
}

fn resume_value(resume: &Resume, letters: &[Letter], photos: &Photos) -> Value {
    let mut document = to_interchange(resume);
    if let Some(document) = document.as_object_mut() {
        // Not `remove`, which would move the last key into the gap.
        document.shift_remove("photo");
    }
    let mut out = Map::new();
    put(&mut out, "id", Some(resume.id.clone().into()));
    put(
        &mut out,
        "createdAt",
        Some(resume.created_at.clone().into()),
    );
    put(
        &mut out,
        "updatedAt",
        Some(resume.updated_at.clone().into()),
    );
    put(
        &mut out,
        "photo",
        photo_key(photos, resume.header.photo.as_ref()),
    );
    put(&mut out, "resume", Some(document));
    let letters: Vec<_> = letters
        .iter()
        .filter(|letter| letter.resume_id == resume.id)
        .map(letter_value)
        .collect();
    put(&mut out, "letters", Some(letters.into()));
    out.into()
}

/// Field by field, in the web app's order. The profile that holds it says
/// whose it is, and the device that stores it counts its writes.
fn application_value(application: &Application) -> Value {
    let text = |value: &str| Some(Value::from(value));
    let maybe = |value: &Option<String>| value.clone().map(Value::from);
    let mut out = Map::new();
    for (key, value) in [
        ("id", text(&application.id)),
        ("company", text(&application.company)),
        ("role", text(&application.role)),
        ("stage", text(application.stage.id())),
        ("resumeId", maybe(&application.resume_id)),
        ("letterId", maybe(&application.letter_id)),
        ("postingUrl", maybe(&application.posting_url)),
        ("portalUrl", maybe(&application.portal_url)),
        ("companyUrl", maybe(&application.company_url)),
        ("postingText", text(&application.posting_text)),
        ("notes", text(&application.notes)),
        ("appliedAt", maybe(&application.applied_at)),
        ("stageChangedAt", maybe(&application.stage_changed_at)),
        ("createdAt", text(&application.created_at)),
        ("updatedAt", text(&application.updated_at)),
    ] {
        put(&mut out, key, value);
    }
    out.into()
}

pub(crate) fn profile_header(profile: &Profile) -> Value {
    header_value(&profile.header, &Map::new())
}

fn profile_value(backup: &ProfileBackup, photos: &Photos) -> Value {
    let profile = &backup.profile;
    let resumes: Vec<_> = backup
        .resumes
        .iter()
        .map(|resume| resume_value(resume, &backup.letters, photos))
        .collect();
    let applications: Vec<_> = crate::application::applications_of(profile)
        .iter()
        .map(application_value)
        .collect();
    let mut out = Map::new();
    put(&mut out, "id", Some(profile.id.clone().into()));
    put(&mut out, "name", Some(profile.name.clone().into()));
    put(
        &mut out,
        "createdAt",
        Some(profile.created_at.clone().into()),
    );
    put(
        &mut out,
        "updatedAt",
        Some(profile.updated_at.clone().into()),
    );
    put(&mut out, "header", Some(profile_header(profile)));
    put(
        &mut out,
        "photo",
        photo_key(photos, profile.header.photo.as_ref()),
    );
    put(
        &mut out,
        "summary",
        Some(to_markdown(Some(&profile.summary)).into()),
    );
    put(&mut out, "resumes", Some(resumes.into()));
    put(&mut out, "applications", Some(applications.into()));
    out.into()
}

/// Profiles with their résumés, letters, and applications as one compact JSON file.
/// `exported_at` is an ISO date, as `now_iso` gives.
pub fn to_backup(backups: &[ProfileBackup], exported_at: &str) -> String {
    let mut photos: Photos = Vec::new();
    for backup in backups {
        let resumes = backup.resumes.iter().map(|resume| &resume.header);
        for header in std::iter::once(&backup.profile.header).chain(resumes) {
            if let Some(photo) = header.photo.as_deref()
                && !photos.contains(&photo)
            {
                photos.push(photo);
            }
        }
    }
    let stored: Map<String, Value> = photos
        .iter()
        .enumerate()
        .map(|(index, photo)| (format!("p{index}"), (*photo).into()))
        .collect();
    let profiles: Vec<_> = backups
        .iter()
        .map(|backup| profile_value(backup, &photos))
        .collect();
    json!({
        "format": FORMAT,
        "version": NEWEST_VERSION,
        "exportedAt": exported_at,
        "photos": stored,
        "profiles": profiles,
    })
    .to_string()
}
