import { z } from "zod";

/** The select value of "nothing chosen". */
export const NO_CHOICE = "none";

/** What a new letter starts from. Both can be `NO_CHOICE`. */
export const letterCreateSchema = z.object({
  resumeId: z.string(),
  applicationId: z.string(),
});

export type LetterCreateForm = z.infer<typeof letterCreateSchema>;
