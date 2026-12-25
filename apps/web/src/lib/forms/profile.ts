import {
  isLinkPlatform,
  type LinkPlatform,
  MAX_HEADER_LINKS,
} from "@lanjut/resume/header-links";
import type { JSONContent } from "@tiptap/core";
import { z } from "zod";

export const PROFILE_NAME_MAX_LENGTH = 60;

type Translator = (key: string, values?: Record<string, unknown>) => string;

/**
 * A profile: the résumé header fields and the summary it fills new résumés
 * with. The person's name names the profile, so the first name is required;
 * every other field may stay empty, as it may on a résumé.
 */
export function createProfileSchema(t: Translator) {
  const text = z.string();
  return z.object({
    photo: text,
    firstName: z.string().trim().min(1, t("profileNameRequired")),
    lastName: text,
    jobTitle: text,
    email: text,
    phone: text,
    links: z
      .array(
        z.object({
          id: z.string(),
          platform: z.custom<LinkPlatform>(isLinkPlatform),
          url: z.string(),
        }),
      )
      .max(MAX_HEADER_LINKS),
    city: text,
    country: text,
    summary: z.custom<JSONContent>(
      (value) => typeof value === "object" && value !== null,
    ),
  });
}

export type ProfileForm = z.infer<ReturnType<typeof createProfileSchema>>;
