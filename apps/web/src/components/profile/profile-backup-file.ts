import { type Profile, resolveResumeProfileId } from "@lanjut/resume";
import type { ProfileBackupError } from "@lanjut/resume/backup/profile-backup";
import type { ProfileImportPlan } from "@lanjut/resume/backup/profile-import-plan";
import {
  getLetter,
  getResume,
  listApplicationStamps,
  listApplications,
} from "@lanjut/resume/db";
import { A, G, pipe, R } from "@mobily/ts-belt";
import { format } from "date-fns";
import { safeFileName } from "@/components/editor/download-file";
import { useLetterStore, useProfileStore, useResumeStore } from "@/lib/store";
import { putApplicationAnnounced } from "@/lib/store/announced-writes";
import { syncApplicationsFromDisk } from "@/lib/store/application-store";

/** `.json` last, so every file picker and save dialog takes the file. */
const EXTENSION = ".lanjut.json";

// A profile backup holds text and a few photos; a file far past this is
// something else, and reading it would only stall the page.
const MAX_BYTES = 25 * 1024 * 1024;

export type ProfileImportError = ProfileBackupError | "unreadable" | "tooLarge";

async function readyLibrary() {
  const resumes = useResumeStore.getState();
  const letters = useLetterStore.getState();
  await Promise.all([resumes.flush(), letters.flush()]);
  await Promise.all([
    resumes.indexStatus === "ready" ? undefined : resumes.hydrateIndex(),
    letters.indexStatus === "ready" ? undefined : letters.hydrateIndex(),
  ]);
  return {
    profiles: useProfileStore.getState().profiles,
    resumes: useResumeStore.getState().index,
    letters: useLetterStore.getState().index,
  };
}

/**
 * Profiles with all that they own as saved, after any pending edit lands, as one file named `<baseName>.lanjut.json`.
 */
export async function buildProfilesBackup(
  profiles: ReadonlyArray<Profile>,
  baseName: string,
): Promise<File> {
  const { profileBackupToJson } = await import(
    "@lanjut/resume/backup/profile-backup"
  );
  const library = await readyLibrary();
  const backups = await Promise.all(
    A.map(profiles, async (profile) => {
      const resumeIds = pipe(
        library.resumes,
        A.filter(
          (entry) =>
            resolveResumeProfileId(entry.profileId, library.profiles) ===
            profile.id,
        ),
        A.map((entry) => entry.id),
      );
      const letterIds = pipe(
        library.letters,
        A.filter((entry) => A.includes(resumeIds, entry.resumeId)),
        A.map((entry) => entry.id),
      );
      // An unreadable document is left out rather than failing the whole backup.
      const [resumes, letters, applications] = await Promise.all([
        Promise.all(
          A.map(resumeIds, (id) => getResume(id).catch(() => undefined)),
        ),
        Promise.all(
          A.map(letterIds, (id) => getLetter(id).catch(() => undefined)),
        ),
        listApplications(profile.id),
      ]);
      return {
        profile,
        resumes: A.filter(resumes, G.isNotNullable),
        letters: A.filter(letters, G.isNotNullable),
        applications,
      };
    }),
  );
  const json = profileBackupToJson(backups, new Date().toISOString());
  return new File([json], `${safeFileName(baseName)}${EXTENSION}`, {
    type: "application/json",
  });
}

/** One profile's backup, named after the profile. */
export function buildProfileBackup(
  profile: Profile,
  label: string,
): Promise<File> {
  return buildProfilesBackup([profile], label);
}

/** The name of a backup of several profiles: `lanjut-backup-2026-12-26`. */
export function backupBaseName(now: Date): string {
  return `lanjut-backup-${format(now, "yyyy-MM-dd")}`;
}

/**
 * The backup to hand to the share sheet: the same JSON, named `.txt`. Chrome
 * shares only a fixed list of file types, JSON not among them, and refuses
 * the share outright; plain text goes through every share sheet. The import
 * reads the content, whatever the name.
 */
export function shareableBackup(file: File): File {
  const name = file.name.replace(/\.json$/, ".txt");
  return new File([file], name, { type: "text/plain" });
}

/** The file types the import picker offers: the backup under either name. */
export const BACKUP_ACCEPT = ".json,.txt,application/json,text/plain";

/** Reads a backup file and works out what importing each profile changes. */
export async function planBackupImport(
  file: File,
): Promise<R.Result<ReadonlyArray<ProfileImportPlan>, ProfileImportError>> {
  if (file.size > MAX_BYTES) return R.makeError("tooLarge");
  const text = await file.text().catch(() => undefined);
  if (text === undefined) return R.makeError("unreadable");
  const [backupModule, planModule] = await Promise.all([
    import("@lanjut/resume/backup/profile-backup"),
    import("@lanjut/resume/backup/profile-import-plan"),
  ]);
  const [library, applications] = await Promise.all([
    readyLibrary(),
    listApplicationStamps(),
  ]);
  return R.map(backupModule.parseProfileBackup(text), (backups) =>
    planModule.planBackupImport(backups, {
      profiles: library.profiles,
      resumes: library.resumes,
      letters: library.letters,
      applications,
    }),
  );
}

/**
 * Writes the profiles, résumés, letters, and applications that the plans add
 * and update, then makes `activeId` the active profile.
 */
export async function applyBackupImport(
  plans: ReadonlyArray<ProfileImportPlan>,
  activeId: string,
) {
  await useProfileStore.getState().importProfiles(
    A.map(plans, (plan) => ({
      profile: plan.profile,
      keepLocal: plan.profileAction === "keep" || plan.profileAction === "same",
    })),
    activeId,
  );
  await useResumeStore
    .getState()
    .importResumes(A.flatMap(plans, (plan) => A.concat(plan.add, plan.update)));
  // A letter needs its résumé on the device first.
  await useLetterStore
    .getState()
    .importLetters(A.flatMap(plans, (plan) => plan.letters));
  await Promise.all(
    A.map(
      A.flatMap(plans, (plan) => plan.applications),
      (application) => putApplicationAnnounced(application, "replace"),
    ),
  );
  await syncApplicationsFromDisk();
}
