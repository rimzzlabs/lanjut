import { APPLICATION_STAGES, type ApplicationStage } from "@lanjut/resume";
import { A, S } from "@mobily/ts-belt";
import { z } from "zod";

export const APPLICATION_TEXT_MAX_LENGTH = 120;
export const APPLICATION_POSTING_MAX_LENGTH = 20000;
export const APPLICATION_NOTES_MAX_LENGTH = 4000;

type Translator = (key: string) => string;

/** True for an `http` or `https` address the browser can open. */
export function isWebUrl(value: string): boolean {
  if (!/^https?:\/\//i.test(value)) return false;
  try {
    new URL(value);
    return true;
  } catch {
    return false;
  }
}

/**
 * A link field holds the address after `https://`, which the field shows as a
 * fixed prefix. A pasted scheme is dropped, so it never doubles up.
 */
export function withoutScheme(value: string): string {
  return S.replaceByRe(S.trim(value), /^https?:\/\//i, "");
}

/** The stored link: `https://` and the address, or empty. */
export function withHttps(value: string): string {
  const address = withoutScheme(value);
  return S.isEmpty(address) ? "" : `https://${address}`;
}

function webUrl(t: Translator) {
  return z
    .string()
    .trim()
    .refine(
      (value) => S.isEmpty(withoutScheme(value)) || isWebUrl(withHttps(value)),
      t("urlInvalid"),
    );
}

/**
 * One application in the tracker. The company and the role name it; every
 * other field may stay empty. `resumeId` and `letterId` are
 * `none` when nothing is linked.
 */
export function createApplicationSchema(t: Translator) {
  return z.object({
    company: z
      .string()
      .trim()
      .min(1, t("companyRequired"))
      .max(APPLICATION_TEXT_MAX_LENGTH),
    role: z
      .string()
      .trim()
      .min(1, t("roleRequired"))
      .max(APPLICATION_TEXT_MAX_LENGTH),
    stage: z.custom<ApplicationStage>((value) =>
      A.includes(APPLICATION_STAGES, value as ApplicationStage),
    ),
    resumeId: z.string(),
    letterId: z.string(),
    postingUrl: webUrl(t),
    portalUrl: webUrl(t),
    companyUrl: webUrl(t),
    postingText: z.string().max(APPLICATION_POSTING_MAX_LENGTH),
    notes: z.string().max(APPLICATION_NOTES_MAX_LENGTH),
  });
}

export type ApplicationForm = z.infer<
  ReturnType<typeof createApplicationSchema>
>;

/** The form fields that hold a link. */
export type ApplicationLinkField = "postingUrl" | "portalUrl" | "companyUrl";
