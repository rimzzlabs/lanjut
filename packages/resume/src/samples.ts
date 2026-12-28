import { A, D, pipe } from "@mobily/ts-belt";
import { FIELD_SAMPLES } from "./field-samples";
import { SEED_RESUME } from "./seed";
import { SEED_RESUME_DE } from "./seed-de";
import { SEED_RESUME_ES } from "./seed-es";
import { SEED_RESUME_FR } from "./seed-fr";
import { SEED_RESUME_ID } from "./seed-id";
import { SEED_RESUME_PT } from "./seed-pt";
import { SEED_RESUME_ZH } from "./seed-zh";
import type { Resume, ResumeLanguage } from "./types";

/** The sample résumé in each document language. */
export const SAMPLE_RESUMES: Record<ResumeLanguage, Resume> = {
  en: SEED_RESUME,
  id: SEED_RESUME_ID,
  fr: SEED_RESUME_FR,
  es: SEED_RESUME_ES,
  de: SEED_RESUME_DE,
  pt: SEED_RESUME_PT,
  zh: SEED_RESUME_ZH,
};

/** Every sample person of every field, in every language. */
export const SAMPLE_RESUME_LIST: ReadonlyArray<Resume> = pipe(
  D.values(FIELD_SAMPLES),
  A.map((languages) => D.values(languages)),
  A.flat,
);
