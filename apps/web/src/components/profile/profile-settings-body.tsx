import type { ProfileSettingsSection } from "@/lib/store";
import { ProfileSettingsNew } from "./profile-settings-new";
import { ProfileSettingsPreferences } from "./profile-settings-preferences";
import { ProfileSettingsProfile } from "./profile-settings-profile";

export function ProfileSettingsBody(props: {
  section: ProfileSettingsSection;
}) {
  if (props.section === "new") return <ProfileSettingsNew />;
  if (props.section === "preferences") return <ProfileSettingsPreferences />;
  return <ProfileSettingsProfile />;
}
