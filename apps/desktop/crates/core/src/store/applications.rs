//! Profiles and their job applications on disk. A profile's file holds its
//! applications, and each one counts its own writes, as in
//! `packages/resume/src/db/applications.ts`.

use super::{
    Problem, SaveError, Store, io, is_newer, json_bytes, parse_profile, read_existing, write_atomic,
};
use crate::application::Application;
use crate::backup::Profile;
use crate::backup_plan::{ImportPlan, ProfileAction};
use crate::model::Resume;
use serde_json::Value;
use std::fs;

fn id_of(item: &Value) -> Option<&str> {
    item.get("id").and_then(Value::as_str)
}

fn revision_of(item: &Value) -> u64 {
    item.get("revision").and_then(Value::as_u64).unwrap_or(0)
}

/// Puts an application in the place of the one with its id, or at the end, and
/// keeps the fields of the stored copy that this version does not know.
fn put(applications: &mut Vec<Value>, application: &Application) -> Application {
    let mut next = application.clone();
    let place = applications
        .iter()
        .position(|item| id_of(item) == Some(&application.id));
    let Some(place) = place else {
        next.revision = Some(1);
        applications.push(next.to_value());
        return next;
    };
    next.revision = Some(revision_of(&applications[place]) + 1);
    if let Some(stored) = Application::read(&applications[place]) {
        for (key, value) in stored.extra {
            next.extra.entry(key).or_insert(value);
        }
    }
    applications[place] = next.to_value();
    next
}

impl Store {
    pub fn read_profile(&self, id: &str) -> Result<Option<Profile>, SaveError> {
        match read_existing(&self.profile_path(id), parse_profile)? {
            Some(Err(problem)) => Err(SaveError::Refused(problem)),
            Some(Ok(profile)) => Ok(Some(profile)),
            None => Ok(None),
        }
    }

    fn write_profile(&self, profile: &Profile) -> io::Result<()> {
        write_atomic(&self.profile_path(&profile.id), &json_bytes(profile)?)
    }

    /// Writes a profile's own details and gives the stored copy. The job
    /// applications on disk stay, whatever `profile` holds. `expected` is the
    /// revision that was read last (`0` when there is none), or nothing for a
    /// new profile.
    pub fn save_profile(
        &self,
        profile: &Profile,
        expected: Option<u64>,
    ) -> Result<Profile, SaveError> {
        let _lock = self.lock()?;
        let stored = self.read_profile(&profile.id)?;
        if stored.as_ref().map(Profile::revision) != expected {
            return Err(SaveError::Conflict);
        }
        let mut next = profile.clone();
        if let Some(stored) = stored {
            next.applications = stored.applications;
        }
        let revision = expected.unwrap_or(0) + 1;
        next.extra.insert("revision".into(), revision.into());
        self.write_profile(&next)?;
        Ok(next)
    }

    /// Writes an application into its profile and gives the stored copy, with
    /// its new revision. `expected` is the revision that was read or written
    /// last, or nothing for a new one. `owner` is written too when it has no
    /// file yet, as the web app's guest profile has none.
    pub fn save_application(
        &self,
        owner: &Profile,
        application: &Application,
        expected: Option<u64>,
    ) -> Result<Application, SaveError> {
        let _lock = self.lock()?;
        let mut profile = self
            .read_profile(&owner.id)?
            .unwrap_or_else(|| owner.clone());
        let stored = profile
            .applications
            .iter()
            .find(|item| id_of(item) == Some(&application.id));
        if stored.map(revision_of) != expected {
            return Err(SaveError::Conflict);
        }
        let mut next = application.clone();
        next.profile_id.clone_from(&owner.id);
        let written = put(&mut profile.applications, &next);
        self.write_profile(&profile)?;
        Ok(written)
    }

    /// Deletes an application. One that is not there is no error.
    pub fn delete_application(&self, profile_id: &str, id: &str) -> Result<(), SaveError> {
        let _lock = self.lock()?;
        let Some(mut profile) = self.read_profile(profile_id)? else {
            return Ok(());
        };
        let before = profile.applications.len();
        profile.applications.retain(|item| id_of(item) != Some(id));
        if profile.applications.len() != before {
            self.write_profile(&profile)?;
        }
        Ok(())
    }

    /// Deletes a profile after its applications, and the résumés in `owned`,
    /// move to another one. The edit times stay. The target is written before
    /// anything goes, so a failure can leave a copy but never a loss.
    pub fn remove_profile(
        &self,
        id: &str,
        target_id: &str,
        owned: &[Resume],
    ) -> Result<(), SaveError> {
        let missing = || SaveError::Io(io::ErrorKind::NotFound.into());
        if id == target_id {
            return Err(SaveError::Io(io::ErrorKind::InvalidInput.into()));
        }
        for resume in owned {
            let mut resume = resume.clone();
            let revision = resume.revision.unwrap_or(0);
            resume.profile_id = Some(target_id.into());
            self.save_resume(&resume, Some(revision))?;
        }
        let _lock = self.lock()?;
        let profile = self.read_profile(id)?.ok_or_else(missing)?;
        let mut target = self.read_profile(target_id)?.ok_or_else(missing)?;
        for item in &profile.applications {
            let mut item = item.clone();
            let revision = revision_of(&item) + 1;
            if let Some(fields) = item.as_object_mut() {
                fields.insert("profileId".into(), target_id.into());
                fields.insert("revision".into(), revision.into());
            }
            target
                .applications
                .retain(|known| id_of(known) != id_of(&item));
            target.applications.push(item);
        }
        if !profile.applications.is_empty() {
            self.write_profile(&target)?;
        }
        Ok(fs::remove_file(self.profile_path(id))?)
    }

    /// Writes what the picked plans of a backup change. A résumé or a letter
    /// whose file on this device must not be replaced is left out and comes back, with the
    /// reason. Pin the résumés with no profile first, because an imported
    /// profile can be older than this device's first one.
    pub fn apply_import(&self, plans: &[ImportPlan]) -> Result<Vec<(String, Problem)>, SaveError> {
        let mut refused = Vec::new();
        for plan in plans {
            self.import_details(plan)?;
            for resume in plan.add.iter().chain(&plan.update) {
                match self.read_resume(&resume.id)? {
                    None => {
                        self.save_resume(resume, None)?;
                    }
                    Some(Err(problem)) => refused.push((resume.id.clone(), problem)),
                    Some(Ok(stored)) => {
                        // An edit since the plan was made is newer than the plan.
                        if !is_newer(&resume.updated_at, &stored.updated_at) {
                            continue;
                        }
                        let mut next = resume.clone();
                        for (key, value) in stored.extra {
                            next.extra.entry(key).or_insert(value);
                        }
                        self.save_resume(&next, Some(stored.revision.unwrap_or(0)))?;
                    }
                }
            }
        }
        // A letter needs its résumé on the device first.
        for letter in plans.iter().flat_map(|plan| &plan.letters) {
            if let Some(problem) = self.import_letter(letter)? {
                refused.push((letter.id.clone(), problem));
            }
        }
        Ok(refused)
    }

    fn import_details(&self, plan: &ImportPlan) -> Result<(), SaveError> {
        let _lock = self.lock()?;
        let stored = self.read_profile(&plan.profile.id)?;
        let mut next = match (stored, plan.action) {
            (Some(stored), ProfileAction::Same | ProfileAction::Keep) => stored,
            (Some(stored), _) => {
                let revision = stored.revision() + 1;
                let mut next = plan.profile.clone();
                next.applications = stored.applications;
                for (key, value) in stored.extra {
                    next.extra.entry(key).or_insert(value);
                }
                next.extra.insert("revision".into(), revision.into());
                next
            }
            (None, _) => {
                let mut next = plan.profile.clone();
                next.applications = Vec::new();
                next.extra.insert("revision".into(), 1.into());
                next
            }
        };
        let mut moved = Vec::new();
        for application in &plan.applications {
            // One that only a newer version can read stays as it is.
            let known = next
                .applications
                .iter()
                .find(|item| id_of(item) == Some(&application.id));
            if known.is_some_and(|item| Application::read(item).is_none()) {
                continue;
            }
            put(&mut next.applications, application);
            moved.push(application.id.as_str());
        }
        self.write_profile(&next)?;
        if moved.is_empty() {
            return Ok(());
        }
        // An application id is unique on a device, so one that the file gives
        // to this profile leaves the profile that held it.
        for mut other in self.load()?.profiles {
            let before = other.applications.len();
            other
                .applications
                .retain(|item| id_of(item).is_none_or(|id| !moved.contains(&id)));
            if other.id != next.id && other.applications.len() != before {
                self.write_profile(&other)?;
            }
        }
        Ok(())
    }
}
