import type { Profile } from "@lanjut/resume";
import { S } from "@mobily/ts-belt";

/**
 * The job title on a profile. The person's name is the profile's name, so the
 * line under it does not repeat it.
 */
export function profileDetailText(profile: Profile): string {
  const jobTitle = profile.header.fields.jobTitle;
  return jobTitle?.kind === "plain" ? S.trim(jobTitle.value) : "";
}
