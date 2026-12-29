import {
  type Application,
  createApplication,
  createProfile,
  type Profile,
  type Resume,
  withStage,
} from "@lanjut/resume";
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

function application(id: string, profileId: string): Application {
  return {
    ...createApplication(profileId, id),
    company: "Northwind",
    role: "Platform engineer",
    resumeId: "r-en",
    postingUrl: "https://jobs.example.com/platform",
    postingText: "Go, Kubernetes, on-call.",
    notes: "Referral from a former teammate.",
    createdAt: AT,
    updatedAt: AT,
  };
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
    applications: [
      withStage(application("a-1", "p-work"), "interview", AT),
      application("a-2", "p-work"),
    ],
  },
  {
    profile: profile("p-fr", "Freelance"),
    resumes: [owned(withPhoto(SEED_RESUME_FR), "r-fr", "p-fr")],
    applications: [],
  },
];

function v1File(): string {
  const v3 = JSON.parse(profileBackupToJson(A.take(BACKUPS, 1), AT));
  const { resumes, applications: _, ...first } = v3.profiles[0];
  return JSON.stringify({
    format: v3.format,
    version: 1,
    exportedAt: v3.exportedAt,
    profile: first,
    photos: v3.photos,
    resumes,
  });
}

function v2File(): string {
  const v3 = JSON.parse(profileBackupToJson(BACKUPS, AT));
  return JSON.stringify({
    ...v3,
    version: 2,
    profiles: A.map(
      v3.profiles as ReadonlyArray<Record<string, unknown>>,
      (item) => D.deleteKey(item, "applications"),
    ),
  });
}

/** Each profile as `id:résumés:applications`, to compare a read file. */
function shapeOf(backups: ReadonlyArray<ProfileBackup>): string {
  return pipe(
    backups,
    A.map(
      (item) =>
        `${item.profile.id}:${A.length(item.resumes)}:${A.length(item.applications)}`,
    ),
    A.join(","),
  );
}

function shapeFailure(
  name: string,
  text: string,
  expected: string,
): ReadonlyArray<string> {
  return R.match(
    parseProfileBackup(text),
    (backups) => {
      const shape = shapeOf(backups);
      return shape === expected
        ? []
        : [`backup: ${name} reads as "${shape}"; expected "${expected}"`];
    },
    (error) => [`backup: ${name} failed to read: ${error}`],
  );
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
 * once, with their applications; version 1 and 2 files still read; a damaged
 * or newer file is refused.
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
  const twice = JSON.stringify({
    ...file,
    profiles: [file.profiles[0], file.profiles[0]],
  });
  const [work, freelance] = file.profiles;
  const sharedApplication = JSON.stringify({
    ...file,
    profiles: [work, { ...freelance, applications: work.applications }],
  });
  return A.flat([
    roundTrip,
    photos,
    shapeFailure("the written file", json, "p-work:2:2,p-fr:1:0"),
    shapeFailure("a version 2 file", v2File(), "p-work:2:0,p-fr:1:0"),
    shapeFailure("a version 1 file", v1File(), "p-work:2:0"),
    failureOf("a repeated profile", twice, "invalid"),
    failureOf("a repeated application", sharedApplication, "invalid"),
    failureOf(
      "a newer version",
      JSON.stringify({ ...file, version: 4 }),
      "newerVersion",
    ),
    failureOf(
      "an empty list",
      JSON.stringify({ ...file, profiles: [] }),
      "invalid",
    ),
  ]);
}
