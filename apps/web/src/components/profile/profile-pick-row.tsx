import type { Profile } from "@lanjut/resume";
import { Checkbox } from "@lanjut/ui/components/checkbox";
import { cn } from "@lanjut/ui/lib/utils";
import { useId } from "react";
import { useProfileLabel } from "@/hooks/use-profile-label";
import { ProfileAvatar } from "./profile-avatar";

interface ProfilePickRowProps {
  profile: Profile;
  /** What the row holds or changes, under the name. */
  detail: string;
  checked: boolean;
  disabled?: boolean;
  onCheckedChange: (checked: boolean) => void;
}

/** One profile to pick for an export or a restore. The whole row toggles. */
export function ProfilePickRow(props: ProfilePickRowProps) {
  const label = useProfileLabel(props.profile);
  const id = useId();

  return (
    <li>
      <label
        htmlFor={id}
        className={cn(
          "flex h-14 cursor-pointer items-center gap-3 px-3 transition-colors hover:bg-muted/60",
          props.disabled &&
            "cursor-not-allowed opacity-60 hover:bg-transparent",
        )}
      >
        <Checkbox
          id={id}
          checked={props.checked}
          disabled={props.disabled}
          onCheckedChange={props.onCheckedChange}
        />
        <ProfileAvatar profile={props.profile} className="size-8" />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="truncate text-sm font-medium">{label}</span>
          <span className="truncate text-xs text-muted-foreground">
            {props.detail}
          </span>
        </span>
      </label>
    </li>
  );
}
