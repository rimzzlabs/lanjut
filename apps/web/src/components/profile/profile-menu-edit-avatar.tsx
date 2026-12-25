import type { Profile } from "@lanjut/resume";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@lanjut/ui/components/tooltip";
import { PencilSimpleIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { ProfileAvatar } from "./profile-avatar";

/** Opens fast, because the pen alone does not say what the click does. */
const TOOLTIP_DELAY = 100;

/** The active profile's avatar with a pen on it. A click edits the profile. */
export function ProfileMenuEditAvatar(props: {
  profile: Profile;
  onEdit: () => void;
}) {
  const t = useTranslations("profile");

  return (
    <Tooltip>
      <TooltipTrigger
        delay={TOOLTIP_DELAY}
        render={
          <button
            type="button"
            onClick={props.onEdit}
            className="group/edit relative shrink-0 cursor-pointer rounded-full outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
          />
        }
      >
        <ProfileAvatar
          profile={props.profile}
          size="lg"
          className="transition-[filter] group-hover/edit:brightness-90"
        />
        <span
          aria-hidden
          className="absolute -right-0.5 -bottom-0.5 flex size-5 items-center justify-center rounded-full bg-background text-foreground ring-1 ring-border transition-colors group-hover/edit:bg-primary group-hover/edit:text-primary-foreground group-hover/edit:ring-primary"
        >
          <PencilSimpleIcon weight="bold" className="size-3" />
        </span>
        <span className="sr-only">{t("editProfile")}</span>
      </TooltipTrigger>
      <TooltipContent>{t("editProfile")}</TooltipContent>
    </Tooltip>
  );
}
