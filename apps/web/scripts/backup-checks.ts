import { createProfile, type Profile, type Resume } from "@lanjut/resume";
import {
  type ProfileBackup,
  parseProfileBackup,
  profileBackupToJson,
} from "@lanjut/resume/backup/profile-backup";
import { SEED_RESUME } from "@lanjut/resume/seed";
import { SEED_RESUME_FR } from "@lanjut/resume/seed-fr";
import { SEED_RESUME_ID } from "@lanjut/resume/seed-id";
import { A, D, pipe, R } from "@mobily/ts-belt";

const AT = "2026-12-01T08:00:00.000Z";
const PHOTO =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

function profile(id: string, name: string, photo?: string): Profile {
  const base = createProfile(name, id);
  return {
    ...base,
    createdAt: AT,
    updatedAt: AT,
    header: { ...base.header, photo },
  };
}

function owned(resume: Resume, id: string, profileId: string): Resume {
  return { ...resume, id, profileId, createdAt: AT, updatedAt: AT };
}

function withPhoto(resume: Resume): Resume {
  return { ...resume, header: { ...resume.header, photo: PHOTO } };
}

// Two profiles that share one photo, so the file must store it once.
const BACKUPS: ReadonlyArray<ProfileBackup> = [
  {
    profile: profile("p-work", "Work", PHOTO),
    resumes: [
      owned(withPhoto(SEED_RESUME), "r-en", "p-work"),
      owned(SEED_RESUME_ID, "r-id", "p-work"),
    ],
  },
  {
    profile: profile("p-fr", "Freelance"),
    resumes: [owned(withPhoto(SEED_RESUME_FR), "r-fr", "p-fr")],
  },
];

function v1File(): string {
  const v2 = JSON.parse(profileBackupToJson(A.take(BACKUPS, 1), AT));
  const { resumes, ...first } = v2.profiles[0];
  return JSON.stringify({
    format: v2.format,
    version: 1,
    exportedAt: v2.exportedAt,
    profile: first,
    photos: v2.photos,
    resumes,
  });
}

function failureOf(
  name: string,
  text: string,
  expected: string,
): ReadonlyArray<string> {
  return R.match(
    parseProfileBackup(text),
    () => [`backup: ${name} imported; expected "${expected}"`],
    (error) =>
      error === expected
        ? []
        : [`backup: ${name} failed with "${error}"; expected "${expected}"`],
  );
}

/**
 * The profile backup reads back as what it wrote, for several profiles at
 * once; a version 1 file still reads; a damaged or newer file is refused.
 */
export function runBackupChecks(): ReadonlyArray<string> {
  const json = profileBackupToJson(BACKUPS, AT);
  const file = JSON.parse(json);
  const roundTrip = R.match(
    parseProfileBackup(json),
    (backups) =>
      profileBackupToJson(backups, AT) === json
        ? []
        : ["backup: the file does not read back as the same profiles"],
    (error) => [`backup: the written file failed to read: ${error}`],
  );
  const photos =
    A.length(D.keys(file.photos ?? {})) === 1
      ? []
      : ["backup: a shared photo is stored more than once"];
  const v1 = R.match(
    parseProfileBackup(v1File()),
    (backups) => {
      const shape = pipe(
        backups,
        A.map((item) => `${item.profile.id}:${A.length(item.resumes)}`),
        A.join(","),
      );
      return shape === "p-work:2"
        ? []
        : [`backup: a version 1 file reads as "${shape}"`];
    },
    (error) => [`backup: a version 1 file failed to read: ${error}`],
  );
  const twice = JSON.stringify({
    ...file,
    profiles: [file.profiles[0], file.profiles[0]],
  });
  return A.flat([
    roundTrip,
    photos,
    v1,
    failureOf("a repeated profile", twice, "invalid"),
    failureOf(
      "a newer version",
      JSON.stringify({ ...file, version: 3 }),
      "newerVersion",
    ),
    failureOf(
      "an empty list",
      JSON.stringify({ ...file, profiles: [] }),
      "invalid",
    ),
  ]);
}
