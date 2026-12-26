import type { Profile } from "@lanjut/resume";
import { revisionOf } from "@lanjut/resume/db";
import { useState } from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { EditLockFrame } from "@/components/shared/edit-lock-frame";
import { useEditLock } from "@/hooks/use-edit-lock";
import type { EditLockHooks } from "@/lib/edit-lock";
import { useProfileStore } from "@/lib/store";
import { syncProfilesFromDisk } from "@/lib/store/profile-store";
import { ProfileForm } from "./profile-form";

// A profile saves on submit, so nothing is pending when this window gives it
// up. After a takeover, the form loads what the other window saved.
const PROFILE_LOCK: EditLockHooks = { afterTake: syncProfilesFromDisk };

/**
 * A saved profile's form. One window edits a profile at a time: another
 * window that shows it is frozen. The form remounts on a revision that this
 * form did not write, so an auto-save never resets what the person types.
 */
export function ProfileLockedForm(props: {
  profile: Profile;
  autoSave?: boolean;
}) {
  const { profile } = props;
  const t = useTranslations("profile");
  const saveProfile = useProfileStore((state) => state.saveProfile);
  const lock = useEditLock("profile", profile.id, PROFILE_LOCK);
  const revision = revisionOf(profile);
  const [written, setWritten] = useState<number>();
  const [tracked, setTracked] = useState({ revision, epoch: 0 });

  if (tracked.revision !== revision) {
    const epoch = revision === written ? tracked.epoch : tracked.epoch + 1;
    setTracked({ revision, epoch });
  }

  async function save(next: Profile): Promise<boolean> {
    setWritten(revisionOf(next) + 1);
    if (!props.autoSave) return saveProfile(next);
    const id = `profile-save-${next.id}`;
    toast.loading(t("autoSaving"), { id });
    const saved = await saveProfile(next);
    if (saved) toast.success(t("autoSaved"), { id });
    else toast.dismiss(id);
    return saved;
  }

  return (
    <EditLockFrame
      item="profile"
      frozen={lock.frozen}
      taking={lock.taking}
      onTakeOver={lock.takeOver}
    >
      <ProfileForm
        key={`${profile.id}:${tracked.epoch}`}
        profile={profile}
        submitLabel={t("save")}
        autoSave={props.autoSave}
        onSubmit={save}
      />
    </EditLockFrame>
  );
}
