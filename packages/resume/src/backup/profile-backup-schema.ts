import { A } from "@mobily/ts-belt";
import { z } from "zod";
import { APPLICATION_STAGES, type ApplicationStage } from "../application";
import {
  interchangeHeaderSchema,
  interchangePhotoSchema,
} from "../interchange/schema";

export const PROFILE_BACKUP_FORMAT = "lanjut-profile";
/**
 * Version 3 adds each profile's job applications. Version 2 holds a list of
 * profiles and version 1 held one. Both still read, with no applications.
 */
export const PROFILE_BACKUP_VERSION = 3;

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

const backupResumeSchema = z.strictObject({
  id: z.string().min(1),
  createdAt: isoDate,
  updatedAt: isoDate,
  photo: photoRef.optional(),
  resume: z.record(z.string(), z.unknown()),
});

const optionalText = z.string().optional();

/** An `Application` with no profile id (its profile holds it) or revision. */
const backupApplicationSchema = z.strictObject({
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

/**
 * A profile backup: profiles with their résumés and job applications, for
 * moving them to another device. Each résumé is the interchange document (`interchangeSchema`)
 * beside its id and edit times, which the interchange leaves out. Objects are
 * strict, like the interchange, so a damaged file fails instead of half
 * importing. A profile, résumé, or application id appears once in the file.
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
    addDuplicateIssues(
      A.flatMap(value.profiles, (profile) =>
        A.map(profile.applications, (application) => application.id),
      ),
      ctx,
      "an application id appears twice",
    );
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
        backupProfileSchema.extend({ resumes: z.array(backupResumeSchema) }),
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
    resumes: z.array(backupResumeSchema),
  })
  .superRefine((value, ctx) => {
    addDuplicateIssues(
      A.map(value.resumes, (resume) => resume.id),
      ctx,
      "a resume id appears twice",
    );
  });

export type ProfileBackupFile = z.infer<typeof profileBackupSchema>;
export type ProfileBackupFileV2 = z.infer<typeof profileBackupV2Schema>;
export type ProfileBackupFileV1 = z.infer<typeof profileBackupV1Schema>;
