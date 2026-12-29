//! A profile backup of the web app (`lanjut-profile`, versions 1 to 3). It
//! mirrors `packages/resume/src/backup/`. A file that is not complete and valid
//! is refused whole.

use serde_json::{Map, Value};

use crate::interchange::{FORMAT as RESUME_FORMAT, from_interchange, read_header};
use crate::interchange_check::is_photo;
use crate::markdown::from_markdown;
use crate::model::{Extra, Header, Resume};

pub const FORMAT: &str = "lanjut-profile";
const NEWEST_VERSION: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupError {
    Syntax,
    /// The file is one résumé, not a backup.
    ResumeFile,
    NotBackup,
    /// A newer Lanjut made the file.
    NewerVersion,
    Invalid,
}

/// A profile as this app stores it. The desktop app has no job tracker, so it
/// keeps the profile's applications as they came.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub header: Header,
    pub summary: Value,
    #[serde(default)]
    pub applications: Vec<Value>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Profile {
    /// Whether it holds no personal information and no summary.
    pub fn is_empty(&self) -> bool {
        let plain = |key: &String| !self.header.fields.plain(key).trim().is_empty();
        self.header.photo.as_deref().is_none_or(str::is_empty)
            && crate::links::printed_links(&self.header).is_empty()
            && !self.header.fields.0.keys().any(plain)
            && crate::rich::is_empty(&crate::rich::blocks_of(Some(&self.summary)))
    }

    /// The person's name, or the name the profile was given.
    pub fn display_name(&self) -> String {
        let fields = &self.header.fields;
        let name = crate::text::join_present(
            &[
                fields.plain("firstName").trim(),
                fields.plain("lastName").trim(),
            ],
            " ",
        );
        if name.is_empty() {
            self.name.trim().into()
        } else {
            name
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProfileBackup {
    pub profile: Profile,
    pub resumes: Vec<Resume>,
}

type Object = Map<String, Value>;
type Read<T> = Result<T, BackupError>;

fn strict<'a>(value: &'a Value, known: &[&str]) -> Read<&'a Object> {
    let object = value.as_object().ok_or(BackupError::Invalid)?;
    if object.keys().any(|key| !known.contains(&key.as_str())) {
        return Err(BackupError::Invalid);
    }
    Ok(object)
}

fn text<'a>(object: &'a Object, key: &str) -> Read<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or(BackupError::Invalid)
}

fn optional_text<'a>(object: &'a Object, key: &str) -> Read<Option<&'a str>> {
    object
        .get(key)
        .map(|value| value.as_str().ok_or(BackupError::Invalid))
        .transpose()
}

fn id_of(object: &Object) -> Read<String> {
    let id = text(object, "id")?;
    if id.is_empty() {
        return Err(BackupError::Invalid);
    }
    Ok(id.into())
}

fn date(object: &Object, key: &str) -> Read<String> {
    let value = text(object, key)?;
    value
        .parse::<jiff::Timestamp>()
        .map_err(|_| BackupError::Invalid)?;
    Ok(value.into())
}

fn list<'a>(object: &'a Object, key: &str) -> Read<&'a [Value]> {
    let items = object.get(key).and_then(Value::as_array);
    items.map(Vec::as_slice).ok_or(BackupError::Invalid)
}

fn photo_of<'a>(photos: &'a Object, object: &Object) -> Read<Option<&'a str>> {
    let Some(key) = optional_text(object, "photo")? else {
        return Ok(None);
    };
    let photo = photos.get(key).and_then(Value::as_str);
    photo.map(Some).ok_or(BackupError::Invalid)
}

fn read_resume(item: &Value, photos: &Object, profile_id: &str) -> Read<Resume> {
    let object = strict(item, &["id", "createdAt", "updatedAt", "photo", "resume"])?;
    let mut document = object
        .get("resume")
        .and_then(Value::as_object)
        .cloned()
        .ok_or(BackupError::Invalid)?;
    document.remove("photo");
    if let Some(photo) = photo_of(photos, object)? {
        document.insert("photo".into(), photo.into());
    }
    let mut resume = from_interchange(&document.into(), "").map_err(|_| BackupError::Invalid)?;
    resume.id = id_of(object)?;
    resume.created_at = date(object, "createdAt")?;
    resume.updated_at = date(object, "updatedAt")?;
    resume.profile_id = Some(profile_id.into());
    Ok(resume)
}

const STAGES: [&str; 5] = ["saved", "applied", "interview", "offer", "rejected"];

fn read_application(item: &Value, profile_id: &str) -> Read<Value> {
    let required = ["id", "company", "role", "stage", "postingText", "notes"];
    let optional = ["resumeId", "postingUrl", "portalUrl", "companyUrl"];
    let dates = ["appliedAt", "stageChangedAt"];
    let known: Vec<_> = required
        .into_iter()
        .chain(optional)
        .chain(dates)
        .chain(["createdAt", "updatedAt"])
        .collect();
    let object = strict(item, &known)?;
    id_of(object)?;
    for key in required {
        text(object, key)?;
    }
    for key in optional {
        optional_text(object, key)?;
    }
    for key in dates.into_iter().filter(|key| object.contains_key(*key)) {
        date(object, key)?;
    }
    date(object, "createdAt")?;
    date(object, "updatedAt")?;
    if !STAGES.contains(&text(object, "stage")?) {
        return Err(BackupError::Invalid);
    }
    let mut application = object.clone();
    application.insert("profileId".into(), profile_id.into());
    Ok(application.into())
}

const PROFILE_KEYS: [&str; 7] = [
    "id",
    "name",
    "createdAt",
    "updatedAt",
    "header",
    "photo",
    "summary",
];

/// A header has the interchange's rules, so a whole document checks it.
fn header_is_valid(header: &Value) -> bool {
    let document = serde_json::json!({
        "format": RESUME_FORMAT,
        "version": 1,
        "header": header,
    });
    crate::interchange_check::check(&document).is_empty()
}

fn read_profile(object: &Object, photos: &Object) -> Read<Profile> {
    let header = object.get("header");
    if header.is_some_and(|header| !header_is_valid(header)) {
        return Err(BackupError::Invalid);
    }
    let name = text(object, "name")?;
    if crate::text::js_len(name) > 60 {
        return Err(BackupError::Invalid);
    }
    let (header, _) = read_header(header, photo_of(photos, object)?, None);
    Ok(Profile {
        id: id_of(object)?,
        name: name.into(),
        header,
        summary: from_markdown(optional_text(object, "summary")?.unwrap_or("")),
        applications: Vec::new(),
        created_at: date(object, "createdAt")?,
        updated_at: date(object, "updatedAt")?,
        extra: Extra::new(),
    })
}

fn read_resumes(items: &[Value], photos: &Object, profile_id: &str) -> Read<Vec<Resume>> {
    items
        .iter()
        .map(|item| read_resume(item, photos, profile_id))
        .collect()
}

fn read_listed(item: &Value, photos: &Object, with_applications: bool) -> Read<ProfileBackup> {
    let mut known = PROFILE_KEYS.to_vec();
    known.push("resumes");
    if with_applications {
        known.push("applications");
    }
    let object = strict(item, &known)?;
    let mut profile = read_profile(object, photos)?;
    if with_applications {
        profile.applications = list(object, "applications")?
            .iter()
            .map(|item| read_application(item, &profile.id))
            .collect::<Read<_>>()?;
    }
    let resumes = read_resumes(list(object, "resumes")?, photos, &profile.id)?;
    Ok(ProfileBackup { profile, resumes })
}

fn has_duplicates<'a>(ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = std::collections::HashSet::new();
    ids.into_iter().any(|id| !seen.insert(id))
}

fn application_ids(backup: &ProfileBackup) -> impl Iterator<Item = &str> {
    let applications = backup.profile.applications.iter();
    applications.filter_map(|item| item.get("id")?.as_str())
}

/// Reads a backup of any version as its list of profiles.
pub fn parse_backup(text: &str) -> Read<Vec<ProfileBackup>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let data: Value = serde_json::from_str(text).map_err(|_| BackupError::Syntax)?;
    match data.get("format").and_then(Value::as_str) {
        Some(RESUME_FORMAT) => return Err(BackupError::ResumeFile),
        Some(FORMAT) => {}
        _ => return Err(BackupError::NotBackup),
    }
    let version = data.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version > NEWEST_VERSION {
        return Err(BackupError::NewerVersion);
    }
    let mut known = vec!["format", "version", "exportedAt", "photos"];
    known.extend(if version == 1 {
        ["profile", "resumes"].as_slice()
    } else {
        ["profiles"].as_slice()
    });
    let object = strict(&data, &known)?;
    date(object, "exportedAt")?;
    let empty = Object::new();
    let photos = match object.get("photos") {
        None => &empty,
        Some(photos) => photos.as_object().ok_or(BackupError::Invalid)?,
    };
    if !photos.values().all(is_photo) {
        return Err(BackupError::Invalid);
    }
    let backups = match version {
        1 => {
            let profile = object.get("profile").ok_or(BackupError::Invalid)?;
            let profile = read_profile(strict(profile, &PROFILE_KEYS)?, photos)?;
            let resumes = read_resumes(list(object, "resumes")?, photos, &profile.id)?;
            vec![ProfileBackup { profile, resumes }]
        }
        2 | 3 => list(object, "profiles")?
            .iter()
            .map(|item| read_listed(item, photos, version == 3))
            .collect::<Read<Vec<_>>>()?,
        _ => return Err(BackupError::Invalid),
    };
    let resumes = || backups.iter().flat_map(|backup| &backup.resumes);
    if backups.is_empty()
        || has_duplicates(backups.iter().map(|backup| backup.profile.id.as_str()))
        || has_duplicates(resumes().map(|resume| resume.id.as_str()))
        || has_duplicates(backups.iter().flat_map(application_ids))
    {
        return Err(BackupError::Invalid);
    }
    Ok(backups)
}
