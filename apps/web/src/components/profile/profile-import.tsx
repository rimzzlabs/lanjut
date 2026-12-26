import { Button } from "@lanjut/ui/components/button";
import { Spinner } from "@lanjut/ui/components/spinner";
import { TrayArrowUpIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { ProfileRestoreDialog } from "./profile-restore-dialog";
import { ProfileRestoreInput } from "./profile-restore-input";
import { useProfileRestore } from "./use-profile-restore";

/**
 * The profiles page's import button: pick a backup file, choose its
 * profiles, confirm. `onImported` shows the profile that became active.
 */
export function ProfileImport(props: { onImported: (id: string) => void }) {
  const t = useTranslations("profile");
  const restore = useProfileRestore(props.onImported);

  return (
    <>
      <ProfileRestoreInput restore={restore} />
      <Button
        id="tour-import-profile"
        variant="outline"
        disabled={restore.busy}
        onClick={restore.pick}
      >
        {restore.busy ? <Spinner /> : <TrayArrowUpIcon />}
        {t("importProfile")}
      </Button>
      <ProfileRestoreDialog restore={restore} />
    </>
  );
}
