import { z } from "zod";

export const RESUME_TITLE_MIN_LENGTH = 3;
export const RESUME_TITLE_MAX_LENGTH = 100;

type Translator = (key: string, values?: Record<string, unknown>) => string;

/**
 * Validation for the résumé label used by the create and rename dialogs. `trim`
 * runs before the length checks, so the parsed submit value is already trimmed.
 */
export function createResumeTitleSchema(t: Translator) {
  return z.object({
    title: z
      .string()
      .trim()
      .min(
        RESUME_TITLE_MIN_LENGTH,
        t("titleMin", { min: RESUME_TITLE_MIN_LENGTH }),
      )
      .max(
        RESUME_TITLE_MAX_LENGTH,
        t("titleMax", { max: RESUME_TITLE_MAX_LENGTH }),
      ),
  });
}

export type ResumeTitleForm = z.infer<
  ReturnType<typeof createResumeTitleSchema>
>;

/** Where a newly created document's starting content comes from. */
export const RESUME_SOURCES = ["sample", "empty", "import"] as const;
export type ResumeSource = (typeof RESUME_SOURCES)[number];

/**
 * The create sheet asks only where the content starts. The résumé takes a
 * default name, so creating one never stops at a text field.
 */
export const resumeCreateSchema = z.object({
  source: z.enum(RESUME_SOURCES),
});

export type ResumeCreateForm = z.infer<typeof resumeCreateSchema>;
