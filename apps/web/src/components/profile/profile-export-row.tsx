import type { Profile } from "@lanjut/resume";
import { useProfileResumeCountText } from "@/hooks/use-profile-resumes";
import { ProfilePickRow } from "./profile-pick-row";

interface ProfileExportRowProps {
  profile: Profile;
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
}

/** One profile to put in the backup file, with its résumé count. */
export function ProfileExportRow(props: ProfileExportRowProps) {
  const countText = useProfileResumeCountText(props.profile.id);

  return (
    <ProfilePickRow
      profile={props.profile}
      detail={countText}
      checked={props.checked}
      onCheckedChange={props.onCheckedChange}
    />
  );
}
