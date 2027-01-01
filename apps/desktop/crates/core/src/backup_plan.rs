//! What a backup changes on this device, before anything is written. It mirrors
//! `packages/resume/src/backup/profile-import-plan.ts`. Nothing is ever
//! deleted, and where both have an item, the newer edit wins.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::application::{Application, applications_of};
use crate::backup::{Profile, ProfileBackup};
use crate::backup_write::profile_header;
use crate::letter::Letter;
use crate::markdown::to_markdown;
use crate::model::Resume;
use crate::store::Library;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileAction {
    /// The profile is new on this device.
    Add,
    /// This device has it, with the same details.
    Same,
    /// The file's details replace this device's.
    Update,
    /// This device's details are as new as the file's, or newer.
    Keep,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportPlan {
    pub profile: Profile,
    pub action: ProfileAction,
    /// Résumés this device does not have.
    pub add: Vec<Resume>,
    /// Résumés whose copy in the file is newer than this device's.
    pub update: Vec<Resume>,
    /// How many résumés this device has, as new as the file's or newer.
    pub keep: usize,
    /// Letters this device does not have, or whose file copy is newer.
    pub letters: Vec<Letter>,
    /// Applications this device does not have, or whose file copy is newer.
    pub applications: Vec<Application>,
}

impl ImportPlan {
    /// Whether the import changes anything on this device.
    pub fn changes_device(&self) -> bool {
        matches!(self.action, ProfileAction::Add | ProfileAction::Update)
            || !self.add.is_empty()
            || !self.update.is_empty()
            || !self.letters.is_empty()
            || !self.applications.is_empty()
    }
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let read = |text: &str| text.parse::<jiff::Timestamp>().ok();
    read(candidate)
        .zip(read(current))
        .is_some_and(|(candidate, current)| candidate > current)
}

/// The details a person sees, in a form two devices write alike.
fn details_of(profile: &Profile) -> Value {
    json!([
        profile.name,
        profile_header(profile),
        profile.header.photo.as_deref().unwrap_or(""),
        to_markdown(Some(&profile.summary)),
    ])
}

fn action_of(incoming: &Profile, profiles: &[Profile]) -> ProfileAction {
    let Some(local) = profiles.iter().find(|item| item.id == incoming.id) else {
        return ProfileAction::Add;
    };
    if details_of(local) == details_of(incoming) {
        return ProfileAction::Same;
    }
    if local.is_empty() {
        return ProfileAction::Add;
    }
    if is_newer(&incoming.updated_at, &local.updated_at) {
        ProfileAction::Update
    } else {
        ProfileAction::Keep
    }
}

fn merge<T: Clone>(
    incoming: &[T],
    local: &HashMap<&str, &str>,
    stamp: fn(&T) -> (&str, &str),
) -> (Vec<T>, Vec<T>) {
    let add = incoming
        .iter()
        .filter(|item| !local.contains_key(stamp(item).0));
    let update = incoming.iter().filter(|item| {
        let (id, updated_at) = stamp(item);
        local
            .get(id)
            .is_some_and(|current| is_newer(updated_at, current))
    });
    (add.cloned().collect(), update.cloned().collect())
}

/// How each profile of a backup merges into this device, in file order.
pub fn plan_import(backups: &[ProfileBackup], library: &Library) -> Vec<ImportPlan> {
    let stored: Vec<_> = library.profiles.iter().flat_map(applications_of).collect();
    let applications: HashMap<_, _> = stored
        .iter()
        .map(|item| (item.id.as_str(), item.updated_at.as_str()))
        .collect();
    let resumes: HashMap<_, _> = library
        .resumes
        .iter()
        .map(|item| (item.id.as_str(), item.updated_at.as_str()))
        .collect();
    let letters: HashMap<_, _> = library
        .letters
        .iter()
        .map(|item| (item.id.as_str(), item.updated_at.as_str()))
        .collect();
    backups
        .iter()
        .map(|backup| {
            let (add, update) = merge(&backup.resumes, &resumes, |item: &Resume| {
                (&item.id, &item.updated_at)
            });
            let incoming: Vec<_> = backup
                .profile
                .applications
                .iter()
                .filter_map(Application::read)
                .collect();
            let (mut added, newer) = merge(&incoming, &applications, |item: &Application| {
                (&item.id, &item.updated_at)
            });
            added.extend(newer);
            let (mut new_letters, newer) = merge(&backup.letters, &letters, |item: &Letter| {
                (&item.id, &item.updated_at)
            });
            new_letters.extend(newer);
            ImportPlan {
                action: action_of(&backup.profile, &library.profiles),
                keep: backup.resumes.len() - add.len() - update.len(),
                profile: backup.profile.clone(),
                add,
                update,
                letters: new_letters,
                applications: added,
            }
        })
        .collect()
}
