import { A } from "@mobily/ts-belt";
import { z } from "zod";
import {
  interchangeHeaderSchema,
  interchangePhotoSchema,
} from "../interchange/schema";

export const PROFILE_BACKUP_FORMAT = "lanjut-profile";
/** Version 2 holds a list of profiles. Version 1 held one, and still reads. */
export const PROFILE_BACKUP_VERSION = 2;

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

/**
 * A profile backup: profiles and their résumés, for moving them to another
 * device. Each résumé is the interchange document (`interchangeSchema`)
 * beside its id and edit times, which the interchange leaves out. Objects are
 * strict, like the interchange, so a damaged file fails instead of half
 * importing. A profile or résumé id appears once in the whole file.
 */
export const profileBackupSchema = z
  .strictObject({
    format: z.literal(PROFILE_BACKUP_FORMAT),
    version: z.literal(PROFILE_BACKUP_VERSION),
    exportedAt: isoDate,
    photos: photosSchema,
    profiles: z
      .array(
        backupProfileSchema.extend({ resumes: z.array(backupResumeSchema) }),
      )
      .min(1),
  })
  .superRefine((value, ctx) => {
    addDuplicateIssues(
      A.map(value.profiles, (profile) => profile.id),
      ctx,
      "a profile id appears twice",
    );
    addDuplicateIssues(
      A.flatMap(value.profiles, (profile) =>
        A.map(profile.resumes, (resume) => resume.id),
      ),
      ctx,
      "a resume id appears twice",
    );
  });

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
export type ProfileBackupFileV1 = z.infer<typeof profileBackupV1Schema>;
