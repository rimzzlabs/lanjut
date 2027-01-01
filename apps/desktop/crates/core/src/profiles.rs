//! The profiles of this device: the guest, the names, and what happens to the
//! rest when one goes or a backup comes back. It mirrors
//! `packages/resume/src/profile.ts` and the web app's `profile-store.ts`.

use serde_json::Value;

use crate::backup::{Profile, ProfileBackup};
use crate::backup_plan::ImportPlan;
use crate::letter::Letter;
use crate::model::{Extra, Header, Resume, empty_rich, new_id, now_iso};
use crate::store::{Library, Problem, SaveError, Store};

/// The profile that stands in before the person saves one.
pub const GUEST: &str = "guest";
/// The most characters that a profile's name holds.
pub const NAME_MAX: usize = 60;

impl Profile {
    pub fn new(name: &str) -> Self {
        let now = now_iso();
        Self {
            id: new_id(),
            name: name.into(),
            header: Header::empty(),
            summary: empty_rich(),
            applications: Vec::new(),
            created_at: now.clone(),
            updated_at: now,
            extra: Extra::new(),
        }
    }

    pub fn guest() -> Self {
        let mut guest = Self::new("");
        guest.id = GUEST.into();
        guest
    }

    /// How many times it was written.
    pub fn revision(&self) -> u64 {
        let revision = self.extra.get("revision");
        revision.and_then(Value::as_u64).unwrap_or(0)
    }

    pub fn is_guest(&self) -> bool {
        self.id == GUEST
    }
}

fn name_key(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    words.join(" ").to_lowercase()
}

/// Another profile that goes by this name, whatever its case and spaces.
pub fn same_named<'a>(profiles: &'a [Profile], name: &str, except: &str) -> Option<&'a Profile> {
    let key = name_key(name);
    if key.is_empty() {
        return None;
    }
    profiles
        .iter()
        .find(|profile| profile.id != except && name_key(&profile.display_name()) == key)
}

/// The active profile after a delete: the same one when it stays, else the
/// next one that stays, else the nearest one before it.
pub fn next_active<'a>(profiles: &'a [Profile], gone: &[String], active: &str) -> Option<&'a str> {
    let stays = |profile: &&Profile| !gone.contains(&profile.id);
    let at = profiles
        .iter()
        .position(|profile| profile.id == active)
        .unwrap_or(0);
    let same = profiles.get(at).filter(stays);
    let after = || profiles.iter().skip(at + 1).find(stays);
    let before = || profiles.iter().take(at).rev().find(stays);
    same.or_else(after)
        .or_else(before)
        .map(|profile| profile.id.as_str())
}

impl Library {
    /// The résumés that show under a profile.
    pub fn owned(&self, id: &str) -> Vec<&Resume> {
        let owns = |resume: &&Resume| self.owner(resume).is_some_and(|owner| owner.id == id);
        self.resumes
            .iter()
            .map(AsRef::as_ref)
            .filter(owns)
            .collect()
    }

    /// A profile with its résumés and their letters, for a backup file.
    pub fn backup_of(&self, profile: &Profile) -> ProfileBackup {
        let resumes: Vec<_> = self.owned(&profile.id).into_iter().cloned().collect();
        let is_owned = |letter: &&Letter| resumes.iter().any(|item| item.id == letter.resume_id);
        ProfileBackup {
            profile: profile.clone(),
            letters: self.letters.iter().filter(is_owned).cloned().collect(),
            resumes,
        }
    }
}

impl Store {
    /// Writes a profile over whatever is stored under its id.
    fn replace_profile(&self, profile: &Profile) -> Result<Profile, SaveError> {
        let stored = self.read_profile(&profile.id)?;
        self.save_profile(profile, stored.as_ref().map(Profile::revision))
    }

    /// Saves what the person changed. The guest has nothing to conflict with
    /// until it is saved.
    pub fn save_details(&self, profile: &Profile) -> Result<Profile, SaveError> {
        let mut next = profile.clone();
        next.updated_at = now_iso();
        if next.is_guest() {
            return self.replace_profile(&next);
        }
        self.save_profile(&next, Some(profile.revision()))
    }

    /// Saves a new profile. The guest is saved with it, so the résumés that it
    /// holds keep a profile of their own.
    pub fn add_profile(&self, library: &Library, profile: &Profile) -> Result<(), SaveError> {
        self.save_guest(library)?;
        self.save_profile(profile, None).map(|_| ())
    }

    fn save_guest(&self, library: &Library) -> Result<(), SaveError> {
        let guest = library.profiles.iter().find(|profile| profile.is_guest());
        if let Some(guest) = guest
            && self.read_profile(GUEST)?.is_none()
        {
            self.save_profile(guest, None)?;
        }
        Ok(())
    }

    /// Deletes profiles after their résumés and applications move to `target`.
    /// At least one profile stays.
    pub fn remove_profiles(
        &self,
        library: &Library,
        gone: &[String],
        target: &str,
    ) -> Result<(), SaveError> {
        for id in gone.iter().filter(|id| *id != target) {
            let owned: Vec<_> = library.owned(id).into_iter().cloned().collect();
            self.remove_profile(id, target, &owned)?;
        }
        Ok(())
    }

    /// Writes the picked profiles of a backup. A résumé with no known profile
    /// belongs to the oldest one, and an imported profile can be older, so
    /// those résumés are first pinned to where they show now. The guest of a
    /// device that holds nothing is not saved, so the backup takes its place.
    pub fn restore(
        &self,
        library: &Library,
        plans: &[ImportPlan],
    ) -> Result<Vec<(String, Problem)>, SaveError> {
        let imported = |id: &str| plans.iter().any(|plan| plan.profile.id == id);
        let keeps_guest = !imported(GUEST) && !library.owned(GUEST).is_empty();
        if keeps_guest {
            self.save_guest(library)?;
        }
        if let Some(home) = library.profiles.first() {
            let known = |id: &String| library.profiles.iter().any(|profile| profile.id == *id);
            for resume in &library.resumes {
                if resume.profile_id.as_ref().is_some_and(known) {
                    continue;
                }
                let mut pinned = Resume::clone(resume);
                pinned.profile_id = Some(home.id.clone());
                self.save_resume(&pinned, Some(resume.revision.unwrap_or(0)))?;
            }
        }
        self.apply_import(plans)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(id: &str, first: &str, last: &str) -> Profile {
        let mut profile = Profile::new("");
        profile.id = id.into();
        profile.header.fields.set_plain("firstName", first);
        profile.header.fields.set_plain("lastName", last);
        profile
    }

    #[test]
    fn two_profiles_share_a_name_whatever_the_case_and_the_spaces() {
        let profiles = [named("a", "Ada", "Lovelace"), named("b", "Alan", "")];
        let found = |name: &str, except: &str| {
            same_named(&profiles, name, except).map(|profile| profile.id.as_str())
        };
        assert_eq!(found("  ada   LOVELACE ", "b"), Some("a"));
        assert_eq!(found("Ada Lovelace", "a"), None);
        assert_eq!(found("", "a"), None);
    }

    #[test]
    fn the_profile_after_a_deleted_one_becomes_active() {
        let profiles = ["a", "b", "c"].map(|id| named(id, id, ""));
        let next = |gone: &[&str], active: &str| {
            let gone: Vec<String> = gone.iter().map(ToString::to_string).collect();
            next_active(&profiles, &gone, active).map(ToString::to_string)
        };
        assert_eq!(next(&["a"], "b").as_deref(), Some("b"));
        assert_eq!(next(&["b"], "b").as_deref(), Some("c"));
        assert_eq!(next(&["b", "c"], "b").as_deref(), Some("a"));
    }
}
