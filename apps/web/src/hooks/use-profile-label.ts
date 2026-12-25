import { type Profile, profileDisplayName } from "@lanjut/resume";
import { S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";

/** The person's name on a profile, or the guest label before there is one. */
export function profileLabelOf(profile: Profile, guest: string): string {
  const name = profileDisplayName(profile);
  return S.isEmpty(name) ? guest : name;
}

/** The name a profile shows: the person's, or "Guest" before there is one. */
export function useProfileLabel(profile: Profile): string {
  const t = useTranslations("profile");
  return profileLabelOf(profile, t("guest"));
}
