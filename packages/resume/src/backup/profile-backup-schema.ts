import { A } from "@mobily/ts-belt";
import { z } from "zod";
import { APPLICATION_STAGES, type ApplicationStage } from "../application";
import {
  interchangeHeaderSchema,
  interchangePhotoSchema,
} from "../interchange/schema";

export const PROFILE_BACKUP_FORMAT = "lanjut-profile";
/**
 * Version 4 adds the cover letters of each résumé. Version 3 added its job
 * applications, version 2 holds a list of profiles, and version 1 held one.
 * All of them still read, with what they lack left empty.
 */
export const PROFILE_BACKUP_VERSION = 4;

const isoDate = z
  .string()
  .refine((value) => !Number.isNaN(Date.parse(value)), "expected a date");

/** A key into the file's `photos`, so a shared photo is stored once. */
const photoRef = z.string().min(1);

const backupProfileSchema = z.strictObject({
  id: z.string().min(1),
  // The profile form's own limit.
  name: z.string().max(60),
  createdAt: isoDate,
  updatedAt: isoDate,
  header: interchangeHeaderSchema.optional(),
  photo: photoRef.optional(),
  summary: z.string().optional(),
});

/** The résumé of versions 1 to 3, from before the cover letters. */
const backupResumeV3Schema = z.strictObject({
  id: z.string().min(1),
  createdAt: isoDate,
  updatedAt: isoDate,
  photo: photoRef.optional(),
  resume: z.record(z.string(), z.unknown()),
});

const optionalText = z.string().optional();

/**
 * A cover letter, with its body in the Markdown dialect of the interchange. It
 * names no résumé: it sits inside its own, so the two stay together under any
 * id. An absent text is one that Lanjut writes.
 */
const backupLetterSchema = z.strictObject({
  id: z.string().min(1),
  createdAt: isoDate,
  updatedAt: isoDate,
  title: z.string(),
  date: z.union([z.iso.date(), z.literal("")]),
  recipient: z.strictObject({
    name: z.string(),
    role: z.string(),
    company: z.string(),
    address: z.string(),
  }),
  subject: optionalText,
  subjectRole: optionalText,
  greeting: optionalText,
  body: optionalText,
  closing: optionalText,
  signature: optionalText,
});

const backupResumeSchema = backupResumeV3Schema.extend({
  letters: z.array(backupLetterSchema),
});

/** The version 3 application, from before the cover letters. */
const backupApplicationV3Schema = z.strictObject({
  id: z.string().min(1),
  company: z.string(),
  role: z.string(),
  stage: z.enum(
    APPLICATION_STAGES as unknown as [ApplicationStage, ...ApplicationStage[]],
  ),
  resumeId: optionalText,
  postingUrl: optionalText,
  portalUrl: optionalText,
  companyUrl: optionalText,
  postingText: z.string(),
  notes: z.string(),
  appliedAt: isoDate.optional(),
  stageChangedAt: isoDate.optional(),
  createdAt: isoDate,
  updatedAt: isoDate,
});

/** An `Application` with no profile id (its profile holds it) or revision. */
const backupApplicationSchema = backupApplicationV3Schema.extend({
  letterId: optionalText,
});

const photosSchema = z.record(z.string(), interchangePhotoSchema).optional();

function addDuplicateIssues(
  ids: ReadonlyArray<string>,
  ctx: z.RefinementCtx,
  message: string,
) {
  const seen = new Set<string>();
  A.forEachWithIndex(ids, (index, id) => {
    if (seen.has(id)) ctx.addIssue({ code: "custom", path: [index], message });
    seen.add(id);
  });
}

interface ProfileIds {
  id: string;
  resumes: ReadonlyArray<{ id: string }>;
}

function addProfileIssues(
  profiles: ReadonlyArray<ProfileIds>,
  ctx: z.RefinementCtx,
) {
  addDuplicateIssues(
    A.map(profiles, (profile) => profile.id),
    ctx,
    "a profile id appears twice",
  );
  addDuplicateIssues(
    A.flatMap(profiles, (profile) =>
      A.map(profile.resumes, (resume) => resume.id),
    ),
    ctx,
    "a resume id appears twice",
  );
}

function addApplicationIssues(
  profiles: ReadonlyArray<{ applications: ReadonlyArray<{ id: string }> }>,
  ctx: z.RefinementCtx,
) {
  addDuplicateIssues(
    A.flatMap(profiles, (profile) =>
      A.map(profile.applications, (application) => application.id),
    ),
    ctx,
    "an application id appears twice",
  );
}

/**
 * A profile backup: profiles with their résumés, cover letters, and job
 * applications, for moving them to another device. Each résumé is the
 * interchange document (`interchangeSchema`) beside its letters, its id, and
 * its edit times, which the interchange leaves out. Objects are strict, like
 * the interchange, so a damaged file fails instead of half importing. A
 * profile, résumé, letter, or application id appears once.
 */
export const profileBackupSchema = z
  .strictObject({
    format: z.literal(PROFILE_BACKUP_FORMAT),
    version: z.literal(PROFILE_BACKUP_VERSION),
    exportedAt: isoDate,
    photos: photosSchema,
    profiles: z
      .array(
        backupProfileSchema.extend({
          resumes: z.array(backupResumeSchema),
          applications: z.array(backupApplicationSchema),
        }),
      )
      .min(1),
  })
  .superRefine((value, ctx) => {
    addProfileIssues(value.profiles, ctx);
    addApplicationIssues(value.profiles, ctx);
    addDuplicateIssues(
      A.flatMap(value.profiles, (profile) =>
        A.flatMap(profile.resumes, (resume) =>
          A.map(resume.letters, (letter) => letter.id),
        ),
      ),
      ctx,
      "a letter id appears twice",
    );
  });

/** The version 3 file: no cover letters. */
export const profileBackupV3Schema = z
  .strictObject({
    format: z.literal(PROFILE_BACKUP_FORMAT),
    version: z.literal(3),
    exportedAt: isoDate,
    photos: photosSchema,
    profiles: z
      .array(
        backupProfileSchema.extend({
          resumes: z.array(backupResumeV3Schema),
          applications: z.array(backupApplicationV3Schema),
        }),
      )
      .min(1),
  })
  .superRefine((value, ctx) => {
    addProfileIssues(value.profiles, ctx);
    addApplicationIssues(value.profiles, ctx);
  });

/** The version 2 file: profiles and their résumés, with no applications. */
export const profileBackupV2Schema = z
  .strictObject({
    format: z.literal(PROFILE_BACKUP_FORMAT),
    version: z.literal(2),
    exportedAt: isoDate,
    photos: photosSchema,
    profiles: z
      .array(
        backupProfileSchema.extend({ resumes: z.array(backupResumeV3Schema) }),
      )
      .min(1),
  })
  .superRefine((value, ctx) => addProfileIssues(value.profiles, ctx));

/** The version 1 file: one profile, with its résumés beside it. */
export const profileBackupV1Schema = z
  .strictObject({
    format: z.literal(PROFILE_BACKUP_FORMAT),
    version: z.literal(1),
    exportedAt: isoDate,
    profile: backupProfileSchema,
    photos: photosSchema,
    resumes: z.array(backupResumeV3Schema),
  })
  .superRefine((value, ctx) => {
    addDuplicateIssues(
      A.map(value.resumes, (resume) => resume.id),
      ctx,
      "a resume id appears twice",
    );
  });

export type ProfileBackupFile = z.infer<typeof profileBackupSchema>;
export type ProfileBackupFileV3 = z.infer<typeof profileBackupV3Schema>;
export type ProfileBackupFileV2 = z.infer<typeof profileBackupV2Schema>;
export type ProfileBackupFileV1 = z.infer<typeof profileBackupV1Schema>;
