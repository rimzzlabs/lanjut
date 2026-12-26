import type { Profile } from "@lanjut/resume";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { profileLabelOf } from "@/hooks/use-profile-label";
import { useProfileStore } from "@/lib/store";

/**
 * Tells the person a new profile is saved. A new profile does not become
 * the active one by itself: the toast's action switches to it.
 */
export function useProfileCreatedToast() {
  const t = useTranslations("profile");
  const setActive = useProfileStore((state) => state.setActive);

  return function showCreated(profile: Profile) {
    toast.success(
      t("newCreated", { name: profileLabelOf(profile, t("newShort")) }),
      {
        action: {
          label: t("newSwitch"),
          onClick: () => void setActive(profile.id),
        },
      },
    );
  };
}
