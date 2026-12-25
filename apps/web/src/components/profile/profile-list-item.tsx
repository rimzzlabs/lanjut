import type { Profile } from "@lanjut/resume";
import { Badge } from "@lanjut/ui/components/badge";
import { A, pipe, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useProfileLabel } from "@/hooks/use-profile-label";
import { useProfileResumeCountText } from "@/hooks/use-profile-resumes";
import { ProfileAvatar } from "./profile-avatar";
import { profileDetailText } from "./profile-detail-text";

interface ProfileListItemProps {
  profile: Profile;
  active: boolean;
  selected: boolean;
  onOpen: () => void;
}

/**
 * One profile: its avatar, the person's name, the job title, how many résumés it
 * holds, and whether it is active.
 */
export function ProfileListItem(props: ProfileListItemProps) {
  const t = useTranslations("profile");
  const label = useProfileLabel(props.profile);
  const detail = profileDetailText(props.profile);
  const countText = useProfileResumeCountText(props.profile.id);

  return (
    <button
      type="button"
      aria-current={props.selected ? "true" : undefined}
      onClick={props.onOpen}
      className="flex w-full cursor-pointer items-center gap-3 rounded-xl border bg-card p-3 text-left outline-none transition-colors hover:border-ring/50 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 aria-current:border-primary/60 aria-current:bg-primary/4 dark:aria-current:bg-primary/10"
    >
      <ProfileAvatar profile={props.profile} size="lg" />
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="truncate text-sm font-medium">{label}</span>
        <span className="truncate text-xs text-muted-foreground">
          {pipe([detail, countText], A.filter(S.isNotEmpty), A.join(" · "))}
        </span>
      </span>
      {props.active && <Badge variant="secondary">{t("active")}</Badge>}
    </button>
  );
}
