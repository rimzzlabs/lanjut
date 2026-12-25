import { createProfile, type Profile, profilePersonName } from "@lanjut/resume";
import { S } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { PROFILE_NAME_MAX_LENGTH } from "@/lib/forms/profile";
import { useProfileSettingsStore, useProfileStore } from "@/lib/store";
import { ProfileForm } from "./profile-form";
import { ProfileSettingsHeading } from "./profile-settings-heading";
import { useProfileCreatedToast } from "./use-profile-created-toast";

/** A profile closed before it had a name takes the person's, or "New profile". */
function namedProfile(profile: Profile, fallback: string): Profile {
  if (S.isNotEmpty(S.trim(profile.name))) return profile;
  const person = S.trim(profilePersonName(profile));
  const name = S.isEmpty(person) ? fallback : person;
  return { ...profile, name: S.slice(name, 0, PROFILE_NAME_MAX_LENGTH) };
}

/**
 * A new profile. Saving it closes the sheet, and a toast offers to switch to
 * it. Closed with changes and no save, it saves itself.
 */
export function ProfileSettingsNew() {
  const t = useTranslations("profile");
  const [draft] = useState(() => createProfile(""));
  const addProfile = useProfileStore((state) => state.addProfile);
  const setOpen = useProfileSettingsStore((state) => state.setOpen);
  const showCreated = useProfileCreatedToast();

  async function saveOnLeave(profile: Profile) {
    const named = namedProfile(profile, t("newShort"));
    await addProfile(named, false);
    showCreated(named);
  }

  return (
    <div className="flex flex-col gap-8">
      <ProfileSettingsHeading
        title={t("newTitle")}
        description={t("newDescription")}
      />
      <ProfileForm
        profile={draft}
        submitLabel={t("create")}
        onSubmit={async (profile) => {
          await addProfile(profile, false);
          setOpen(false);
          showCreated(profile);
          return true;
        }}
        onLeave={(profile) => void saveOnLeave(profile)}
      />
    </div>
  );
}
