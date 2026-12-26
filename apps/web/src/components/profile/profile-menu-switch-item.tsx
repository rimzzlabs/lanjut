import type { Profile } from "@lanjut/resume";
import { cn } from "@lanjut/ui/lib/utils";
import { S } from "@mobily/ts-belt";
import { CheckIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useProfileLabel } from "@/hooks/use-profile-label";
import { useProfileResumeCountText } from "@/hooks/use-profile-resumes";
import { useProfileStore } from "@/lib/store";
import { ProfileAvatar } from "./profile-avatar";

interface ProfileMenuSwitchItemProps {
  profile: Profile;
  selected: boolean;
  /** True while any profile is selected: a row tap then selects, too. */
  selecting: boolean;
  onToggle: () => void;
  onDone: () => void;
}

/**
 * One profile to switch to. The row makes it active. The avatar is its own
 * toggle button that selects it: a pointer over it shows the box, a selected
 * profile keeps it, and every other row keeps its avatar.
 */
export function ProfileMenuSwitchItem(props: ProfileMenuSwitchItemProps) {
  const t = useTranslations("profile.select");
  const label = useProfileLabel(props.profile);
  const countText = useProfileResumeCountText(props.profile.id);
  const setActive = useProfileStore((state) => state.setActive);

  return (
    <li
      className={cn(
        "group/row relative flex h-12 items-center rounded-md transition-colors hover:bg-muted",
        props.selected && "bg-primary/8 hover:bg-primary/12",
      )}
    >
      <button
        type="button"
        aria-pressed={props.selected}
        aria-label={t("one", { name: label })}
        onClick={props.onToggle}
        className="group/box relative z-10 ml-2.5 size-8 shrink-0 cursor-pointer rounded-full outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
      >
        <ProfileAvatar
          profile={props.profile}
          className={cn(
            // The avatar stays as a soft silhouette under the box.
            "transition-[filter,opacity] group-hover/box:opacity-60 group-hover/box:blur-[2px] group-focus-visible/box:opacity-60 group-focus-visible/box:blur-[2px]",
            props.selected && "opacity-0",
          )}
        />
        <span
          aria-hidden
          className={cn(
            "absolute inset-0 flex items-center justify-center rounded-full border-2 transition-opacity",
            "border-foreground/70 bg-foreground/10 opacity-0 group-hover/box:opacity-100 group-focus-visible/box:opacity-100",
            props.selected &&
              "border-primary bg-primary text-primary-foreground",
            props.selected && "opacity-100",
          )}
        >
          {props.selected && <CheckIcon weight="bold" className="size-4" />}
        </span>
      </button>
      <button
        type="button"
        onClick={() => {
          if (props.selecting) return props.onToggle();
          props.onDone();
          void setActive(props.profile.id);
        }}
        className="flex h-full min-w-0 flex-1 cursor-pointer flex-col items-start justify-center rounded-md pr-2.5 pl-3 text-left text-sm outline-none after:absolute after:inset-0 after:rounded-md focus-visible:after:ring-3 focus-visible:after:ring-ring/50"
      >
        <span className="max-w-full truncate">{label}</span>
        {S.isNotEmpty(countText) && (
          <span className="text-xs text-muted-foreground">{countText}</span>
        )}
      </button>
    </li>
  );
}
