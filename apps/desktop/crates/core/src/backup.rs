//! A profile backup of the web app (`lanjut-profile`, versions 1 to 4). It
//! mirrors `packages/resume/src/backup/`. A file that is not complete and valid
//! is refused whole.

use serde_json::{Map, Value};

use crate::interchange::{FORMAT as RESUME_FORMAT, from_interchange, read_header};
use crate::interchange_check::is_photo;
use crate::letter::{LETTER_VERSION, Letter, Recipient, is_day};
use crate::markdown::from_markdown;
use crate::model::{Extra, Header, Resume};

pub const FORMAT: &str = "lanjut-profile";
pub(crate) const NEWEST_VERSION: u64 = 4;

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
    /// The letters of `resumes`. One of another résumé is not written.
    pub letters: Vec<Letter>,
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

/// A letter of the file. The résumé around it says whose it is.
fn read_letter(item: &Value, resume_id: &str) -> Read<Letter> {
    let object = strict(
        item,
        &[
            "id",
            "createdAt",
            "updatedAt",
            "title",
            "date",
            "recipient",
            "subject",
            "subjectRole",
            "greeting",
            "body",
            "closing",
            "signature",
        ],
    )?;
    let day = text(object, "date")?;
    if !day.is_empty() && !is_day(day) {
        return Err(BackupError::Invalid);
    }
    let recipient = object.get("recipient").ok_or(BackupError::Invalid)?;
    let recipient = strict(recipient, &["name", "role", "company", "address"])?;
    let to = |key: &str| text(recipient, key).map(Into::into);
    let maybe = |key: &str| Ok(optional_text(object, key)?.map(Into::into));
    Ok(Letter {
        id: id_of(object)?,
        schema_version: LETTER_VERSION,
        resume_id: resume_id.into(),
        title: text(object, "title")?.into(),
        date: day.into(),
        recipient: Recipient {
            name: to("name")?,
            role: to("role")?,
            company: to("company")?,
            address: to("address")?,
            extra: Extra::new(),
        },
        subject: maybe("subject")?,
        subject_role: maybe("subjectRole")?,
        greeting: maybe("greeting")?,
        body: optional_text(object, "body")?.map(from_markdown),
        closing: maybe("closing")?,
        signature: maybe("signature")?,
        revision: None,
        created_at: date(object, "createdAt")?,
        updated_at: date(object, "updatedAt")?,
        extra: Extra::new(),
    })
}

/// A résumé of the file with its letters, which it has from version 4 on.
fn read_resume(
    item: &Value,
    photos: &Object,
    profile_id: &str,
    version: u64,
) -> Read<(Resume, Vec<Letter>)> {
    let mut known = vec!["id", "createdAt", "updatedAt", "photo", "resume"];
    if version >= 4 {
        known.push("letters");
    }
    let object = strict(item, &known)?;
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
    let letters = if version >= 4 {
        list(object, "letters")?
            .iter()
            .map(|item| read_letter(item, &resume.id))
            .collect::<Read<_>>()?
    } else {
        Vec::new()
    };
    Ok((resume, letters))
}

const STAGES: [&str; 5] = ["saved", "applied", "interview", "offer", "rejected"];

fn read_application(item: &Value, profile_id: &str, version: u64) -> Read<Value> {
    let required = ["id", "company", "role", "stage", "postingText", "notes"];
    let mut optional = vec!["resumeId", "postingUrl", "portalUrl", "companyUrl"];
    if version >= 4 {
        optional.push("letterId");
    }
    let dates = ["appliedAt", "stageChangedAt"];
    let known: Vec<_> = required
        .into_iter()
        .chain(optional.iter().copied())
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

fn read_resumes(
    object: &Object,
    photos: &Object,
    profile: Profile,
    version: u64,
) -> Read<ProfileBackup> {
    let mut resumes = Vec::new();
    let mut letters = Vec::new();
    for item in list(object, "resumes")? {
        let (resume, its_letters) = read_resume(item, photos, &profile.id, version)?;
        resumes.push(resume);
        letters.extend(its_letters);
    }
    Ok(ProfileBackup {
        profile,
        resumes,
        letters,
    })
}

fn read_listed(item: &Value, photos: &Object, version: u64) -> Read<ProfileBackup> {
    let mut known = PROFILE_KEYS.to_vec();
    known.push("resumes");
    if version >= 3 {
        known.push("applications");
    }
    let object = strict(item, &known)?;
    let mut profile = read_profile(object, photos)?;
    if version >= 3 {
        profile.applications = list(object, "applications")?
            .iter()
            .map(|item| read_application(item, &profile.id, version))
            .collect::<Read<_>>()?;
    }
    read_resumes(object, photos, profile, version)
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
            vec![read_resumes(object, photos, profile, version)?]
        }
        2..=NEWEST_VERSION => list(object, "profiles")?
            .iter()
            .map(|item| read_listed(item, photos, version))
            .collect::<Read<Vec<_>>>()?,
        _ => return Err(BackupError::Invalid),
    };
    let resumes = || backups.iter().flat_map(|backup| &backup.resumes);
    let letters = || backups.iter().flat_map(|backup| &backup.letters);
    if backups.is_empty()
        || has_duplicates(backups.iter().map(|backup| backup.profile.id.as_str()))
        || has_duplicates(resumes().map(|resume| resume.id.as_str()))
        || has_duplicates(backups.iter().flat_map(application_ids))
        || has_duplicates(letters().map(|letter| letter.id.as_str()))
    {
        return Err(BackupError::Invalid);
    }
    Ok(backups)
}
