import type { Profile } from "@lanjut/resume";
import { S } from "@mobily/ts-belt";
import { useProfileLabel } from "@/hooks/use-profile-label";
import { useProfileResumeCountText } from "@/hooks/use-profile-resumes";
import { ProfileAvatar } from "./profile-avatar";

/** One profile the delete takes away: its avatar, name, and résumé count. */
export function ProfileDeleteDialogItem(props: { profile: Profile }) {
  const label = useProfileLabel(props.profile);
  const countText = useProfileResumeCountText(props.profile.id);

  return (
    <li className="flex items-center gap-3 px-3 py-2">
      <ProfileAvatar profile={props.profile} size="sm" />
      <span className="flex min-w-0 flex-col">
        <span className="truncate text-sm font-medium">{label}</span>
        {S.isNotEmpty(countText) && (
          <span className="text-xs text-muted-foreground">{countText}</span>
        )}
      </span>
    </li>
  );
}
