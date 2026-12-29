import { A, D, F, G, O, pipe, R } from "@mobily/ts-belt";
import type { Application } from "../application";
import {
  headerFromInterchange,
  headerToInterchange,
  resumeToInterchange,
} from "../interchange/codec";
import { importParsedResume } from "../interchange/import-file";
import { markdownToTiptap, tiptapToMarkdown } from "../interchange/markdown";
import { INTERCHANGE_FORMAT } from "../interchange/schema";
import { validateInterchange } from "../interchange/validate";
import type { CoverLetter } from "../letter/letter";
import type { Profile } from "../profile";
import type { Resume } from "../types";
import { decodeLetter, encodeLetter } from "./letter-backup";
import {
  PROFILE_BACKUP_FORMAT,
  PROFILE_BACKUP_VERSION,
  type ProfileBackupFile,
  type ProfileBackupFileV1,
  type ProfileBackupFileV2,
  type ProfileBackupFileV3,
  profileBackupSchema,
  profileBackupV1Schema,
  profileBackupV2Schema,
  profileBackupV3Schema,
} from "./profile-backup-schema";

/** A profile with all that it owns, from a backup file. */
export interface ProfileBackup {
  profile: Profile;
  /** Full résumés with the file's ids and edit times, owned by `profile`. */
  resumes: ReadonlyArray<Resume>;
  /** Full letters with the file's ids and edit times, owned by `profile`. */
  letters: ReadonlyArray<CoverLetter>;
  /** Owned by `profile`, with no revision: the device that stores one counts. */
  applications: ReadonlyArray<Application>;
}

/**
 * Why a file did not import. `resumeFile` is a single résumé's JSON, which
 * belongs in the editor's import; `newerVersion` came from a newer app.
 */
export type ProfileBackupError =
  | "syntax"
  | "resumeFile"
  | "notBackup"
  | "newerVersion"
  | "invalid";

type PhotoKeys = Readonly<Record<string, string>>;
type BackupProfile = ProfileBackupFile["profiles"][number];
type BackupResume = BackupProfile["resumes"][number];
type BackupApplication = BackupProfile["applications"][number];

function photoKeyOf(keys: PhotoKeys, photo: string | undefined) {
  return photo === undefined ? undefined : keys[photo];
}

/** Field by field, in schema order, so a file reads back and writes alike. */
function encodeApplication(application: Application): BackupApplication {
  return {
    id: application.id,
    company: application.company,
    role: application.role,
    stage: application.stage,
    resumeId: application.resumeId,
    letterId: application.letterId,
    postingUrl: application.postingUrl,
    portalUrl: application.portalUrl,
    companyUrl: application.companyUrl,
    postingText: application.postingText,
    notes: application.notes,
    appliedAt: application.appliedAt,
    stageChangedAt: application.stageChangedAt,
    createdAt: application.createdAt,
    updatedAt: application.updatedAt,
  };
}

function encodeProfile(backup: ProfileBackup, keys: PhotoKeys): BackupProfile {
  const profile = backup.profile;
  return {
    id: profile.id,
    name: profile.name,
    createdAt: profile.createdAt,
    updatedAt: profile.updatedAt,
    header: headerToInterchange(profile.header),
    photo: photoKeyOf(keys, profile.header.photo),
    summary: tiptapToMarkdown(profile.summary),
    resumes: F.toMutable(
      A.map(backup.resumes, (resume) => ({
        id: resume.id,
        createdAt: resume.createdAt,
        updatedAt: resume.updatedAt,
        photo: photoKeyOf(keys, resume.header.photo),
        resume: D.deleteKey(resumeToInterchange(resume), "photo"),
      })),
    ),
    letters: F.toMutable(
      A.map(backup.letters, (letter) =>
        encodeLetter(letter, photoKeyOf(keys, letter.header.photo)),
      ),
    ),
    applications: F.toMutable(A.map(backup.applications, encodeApplication)),
  };
}

/**
 * Profiles with their résumés, letters, and applications as compact JSON. Each
 * photo is stored once under a key that the documents point to, since a
 * person's documents usually share one portrait and it outweighs their text.
 */
export function profileBackupToJson(
  backups: ReadonlyArray<ProfileBackup>,
  exportedAt: string,
): string {
  const photoList = pipe(
    backups,
    A.flatMap((backup) =>
      A.concatMany([
        [backup.profile.header.photo],
        A.map(backup.resumes, (resume) => resume.header.photo),
        A.map(backup.letters, (letter) => letter.header.photo),
      ]),
    ),
    A.filter(G.isString),
    A.uniq,
  );
  const keys: PhotoKeys = D.fromPairs(
    A.mapWithIndex(photoList, (index, photo) => [photo, `p${index}`] as const),
  );
  const file: ProfileBackupFile = {
    format: PROFILE_BACKUP_FORMAT,
    version: PROFILE_BACKUP_VERSION,
    exportedAt,
    photos: D.fromPairs(
      A.mapWithIndex(
        photoList,
        (index, photo) => [`p${index}`, photo] as const,
      ),
    ),
    profiles: F.toMutable(
      A.map(backups, (backup) => encodeProfile(backup, keys)),
    ),
  };
  return JSON.stringify(file);
}

function photoOf(
  photos: PhotoKeys,
  key: string | undefined,
): R.Result<string | undefined, ProfileBackupError> {
  if (key === undefined) return R.makeOk(undefined);
  return pipe(
    D.get(photos, key),
    O.match(
      (photo): R.Result<string | undefined, ProfileBackupError> =>
        R.makeOk(photo),
      () => R.makeError("invalid"),
    ),
  );
}

// Interchange fills what a résumé document leaves out; these only matter
// for a document with no template or language of its own.
const FALLBACK = { title: "", language: "en", templateId: "awal" } as const;

function decodeResume(
  item: BackupResume,
  photos: PhotoKeys,
  profileId: string,
): R.Result<Resume, ProfileBackupError> {
  return pipe(
    photoOf(photos, item.photo),
    R.flatMap((photo) => {
      const parsed = validateInterchange({ ...item.resume, photo });
      const imported = importParsedResume(parsed, FALLBACK);
      if (!imported.ok)
        return R.makeError<Resume, ProfileBackupError>("invalid");
      return R.makeOk<Resume, ProfileBackupError>({
        ...imported.resume,
        id: item.id,
        createdAt: item.createdAt,
        updatedAt: item.updatedAt,
        profileId,
      });
    }),
  );
}

function decodeProfile(
  item: BackupProfile,
  photos: PhotoKeys,
): R.Result<ProfileBackup, ProfileBackupError> {
  const decoded = A.map(item.resumes, (resume) =>
    decodeResume(resume, photos, item.id),
  );
  const letters = A.map(item.letters, (letter) =>
    pipe(
      photoOf(photos, letter.photo),
      R.flatMap((photo): R.Result<CoverLetter, ProfileBackupError> => {
        const read = decodeLetter(letter, photo, item.id);
        return read ? R.makeOk(read) : R.makeError("invalid");
      }),
    ),
  );
  // One bad document rejects the file, as one bad field rejects a document.
  if (A.some(decoded, R.isError) || A.some(letters, R.isError)) {
    return R.makeError("invalid");
  }
  return pipe(
    photoOf(photos, item.photo),
    R.map(
      (photo): ProfileBackup => ({
        profile: {
          id: item.id,
          name: item.name,
          createdAt: item.createdAt,
          updatedAt: item.updatedAt,
          header: headerFromInterchange(item.header, photo),
          summary: markdownToTiptap(item.summary ?? ""),
        },
        resumes: A.filterMap(decoded, R.toOption),
        letters: A.filterMap(letters, R.toOption),
        applications: A.map(
          item.applications,
          (application): Application => ({
            ...application,
            profileId: item.id,
          }),
        ),
      }),
    ),
  );
}

function decodeFile(
  file: ProfileBackupFile,
): R.Result<ReadonlyArray<ProfileBackup>, ProfileBackupError> {
  const photos: PhotoKeys = file.photos ?? {};
  const decoded = A.map(file.profiles, (item) => decodeProfile(item, photos));
  if (A.some(decoded, R.isError)) return R.makeError("invalid");
  return R.makeOk(A.filterMap(decoded, R.toOption));
}

/** A version 3 file is the current file with no cover letters. */
function fromV3(file: ProfileBackupFileV3): ProfileBackupFile {
  return {
    ...file,
    version: PROFILE_BACKUP_VERSION,
    profiles: F.toMutable(
      A.map(file.profiles, (profile) => ({ ...profile, letters: [] })),
    ),
  };
}

/** A version 2 file is the version 3 file with no applications. */
function fromV2(file: ProfileBackupFileV2): ProfileBackupFile {
  return fromV3({
    format: file.format,
    version: 3,
    exportedAt: file.exportedAt,
    photos: file.photos,
    profiles: F.toMutable(
      A.map(file.profiles, (profile) => ({ ...profile, applications: [] })),
    ),
  });
}

/** A version 1 file is the version 2 file with one profile. */
function fromV1(file: ProfileBackupFileV1): ProfileBackupFile {
  return fromV2({
    format: file.format,
    version: 2,
    exportedAt: file.exportedAt,
    photos: file.photos,
    profiles: [{ ...file.profile, resumes: file.resumes }],
  });
}

/** The format and version a JSON value claims, before the full check. */
function claimOf(data: unknown): { format: unknown; version: unknown } {
  if (!G.isObject(data)) return { format: undefined, version: undefined };
  const record = data as Record<string, unknown>;
  return { format: record.format, version: record.version };
}

function checkClaim(data: unknown): R.Result<unknown, ProfileBackupError> {
  const claim = claimOf(data);
  if (claim.format === INTERCHANGE_FORMAT) return R.makeError("resumeFile");
  if (claim.format !== PROFILE_BACKUP_FORMAT) return R.makeError("notBackup");
  if (G.isNumber(claim.version) && claim.version > PROFILE_BACKUP_VERSION) {
    return R.makeError("newerVersion");
  }
  return R.makeOk(data);
}

function validFile(
  data: unknown,
): R.Result<ProfileBackupFile, ProfileBackupError> {
  const version = claimOf(data).version;
  if (version === 1) {
    const parsed = profileBackupV1Schema.safeParse(data);
    return parsed.success
      ? R.makeOk(fromV1(parsed.data))
      : R.makeError("invalid");
  }
  if (version === 2) {
    const parsed = profileBackupV2Schema.safeParse(data);
    return parsed.success
      ? R.makeOk(fromV2(parsed.data))
      : R.makeError("invalid");
  }
  if (version === 3) {
    const parsed = profileBackupV3Schema.safeParse(data);
    return parsed.success
      ? R.makeOk(fromV3(parsed.data))
      : R.makeError("invalid");
  }
  const parsed = profileBackupSchema.safeParse(data);
  return parsed.success ? R.makeOk(parsed.data) : R.makeError("invalid");
}

/**
 * Reads a backup file, of any version, as its list of profiles. Anything
 * short of a complete, valid file is refused.
 */
export function parseProfileBackup(
  text: string,
): R.Result<ReadonlyArray<ProfileBackup>, ProfileBackupError> {
  return pipe(
    R.fromExecution(() => JSON.parse(text) as unknown),
    R.mapError((): ProfileBackupError => "syntax"),
    R.flatMap(checkClaim),
    R.flatMap(validFile),
    R.flatMap(decodeFile),
  );
}
