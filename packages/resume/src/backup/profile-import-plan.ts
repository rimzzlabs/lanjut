import { A, D, O, pipe } from "@mobily/ts-belt";
import type { Application } from "../application";
import { headerToInterchange } from "../interchange/codec";
import { tiptapToMarkdown } from "../interchange/markdown";
import type { CoverLetter } from "../letter/letter";
import { isProfileEmpty, type Profile } from "../profile";
import type { Resume } from "../types";
import type { ProfileBackup } from "./profile-backup";

/** What this device holds, to compare a backup against. */
export interface LocalLibrary {
  profiles: ReadonlyArray<Profile>;
  /** Every résumé on the device, from any profile. */
  resumes: ReadonlyArray<Stamp>;
  /** Every cover letter on the device, from any profile. */
  letters: ReadonlyArray<Stamp>;
  /** Every job application on the device, from any profile. */
  applications: ReadonlyArray<Stamp>;
}

/** An item's id and its last edit, which decide how it merges. */
export interface Stamp {
  id: string;
  updatedAt: string;
}

/**
 * - `add`: the profile is new on this device.
 * - `same`: this device has it, with the same details.
 * - `update`: the file's details replace this device's.
 * - `keep`: this device's details are as new as the file's, or newer.
 */
export type ProfileImportAction = "add" | "same" | "update" | "keep";

export interface ProfileImportPlan {
  profile: Profile;
  profileAction: ProfileImportAction;
  /** Résumés this device does not have. */
  add: ReadonlyArray<Resume>;
  /** Résumés whose copy in the file is newer than this device's. */
  update: ReadonlyArray<Resume>;
  /** Résumés this device already has, as new as the file's or newer. */
  keep: number;
  /** Letters this device does not have, or whose file copy is newer. */
  letters: ReadonlyArray<CoverLetter>;
  /** Applications this device does not have, or whose file copy is newer. */
  applications: ReadonlyArray<Application>;
}

function isNewer(candidate: string, current: string): boolean {
  return Date.parse(candidate) > Date.parse(current);
}

/** The details a person sees, in a form two devices write alike. */
function detailsOf(profile: Profile): string {
  return JSON.stringify([
    profile.name,
    headerToInterchange(profile.header),
    profile.header.photo ?? "",
    tiptapToMarkdown(profile.summary),
  ]);
}

function profileActionOf(
  incoming: Profile,
  profiles: ReadonlyArray<Profile>,
): ProfileImportAction {
  return pipe(
    A.find(profiles, (profile) => profile.id === incoming.id),
    O.match(
      (local) => {
        if (detailsOf(local) === detailsOf(incoming)) return "same";
        // An empty profile, such as the unsaved guest on a new device, has
        // nothing to keep or replace, whatever its edit time says.
        if (isProfileEmpty(local)) return "add";
        return isNewer(incoming.updatedAt, local.updatedAt) ? "update" : "keep";
      },
      () => "add",
    ),
  );
}

interface Merge<T extends Stamp> {
  add: ReadonlyArray<T>;
  update: ReadonlyArray<T>;
}

/** Splits the file's items into the ones the device lacks and the newer ones. */
function mergeByStamp<T extends Stamp>(
  incoming: ReadonlyArray<T>,
  local: ReadonlyArray<Stamp>,
): Merge<T> {
  const updatedAt = D.fromPairs(
    A.map(local, (entry) => [entry.id, entry.updatedAt] as const),
  );
  return {
    add: A.filter(incoming, (item) => O.isNone(D.get(updatedAt, item.id))),
    update: A.filter(incoming, (item) =>
      pipe(
        D.get(updatedAt, item.id),
        O.mapWithDefault(false, (current) => isNewer(item.updatedAt, current)),
      ),
    ),
  };
}

/**
 * How a backup merges into this device. Nothing here is ever deleted: a
 * résumé, letter, or application the file lacks stays, and where both have one,
 * the newer edit wins.
 */
export function planProfileImport(
  backup: ProfileBackup,
  local: LocalLibrary,
): ProfileImportPlan {
  const resumes = mergeByStamp<Resume>(backup.resumes, local.resumes);
  const letters = mergeByStamp<CoverLetter>(backup.letters, local.letters);
  const applications = mergeByStamp(backup.applications, local.applications);
  return {
    profile: backup.profile,
    profileAction: profileActionOf(backup.profile, local.profiles),
    add: resumes.add,
    update: resumes.update,
    keep:
      A.length(backup.resumes) -
      A.length(resumes.add) -
      A.length(resumes.update),
    letters: A.concat(letters.add, letters.update),
    applications: A.concat(applications.add, applications.update),
  };
}

/** How each profile of a backup merges into this device, in file order. */
export function planBackupImport(
  backups: ReadonlyArray<ProfileBackup>,
  local: LocalLibrary,
): ReadonlyArray<ProfileImportPlan> {
  return A.map(backups, (backup) => planProfileImport(backup, local));
}

/** Whether importing the plan changes anything on this device. */
export function planChangesDevice(plan: ProfileImportPlan): boolean {
  return (
    plan.profileAction === "add" ||
    plan.profileAction === "update" ||
    !A.isEmpty(plan.add) ||
    !A.isEmpty(plan.update) ||
    !A.isEmpty(plan.letters) ||
    !A.isEmpty(plan.applications)
  );
}
