import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPanel,
  AlertDialogTitle,
} from "@lanjut/ui/components/alert-dialog";
import { Button } from "@lanjut/ui/components/button";
import { Spinner } from "@lanjut/ui/components/spinner";
import { A, O, pipe } from "@mobily/ts-belt";
import { DownloadSimpleIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { triggerDownload } from "@/components/editor/download-file";
import { profileLabelOf } from "@/hooks/use-profile-label";
import { useProfileStore } from "@/lib/store";
import { backupBaseName, buildProfilesBackup } from "./profile-backup-file";
import { ProfileExportRow } from "./profile-export-row";
import { ProfilePickList } from "./profile-pick-list";

interface ProfileExportDialogProps {
  /** The profiles checked when the dialog opens. `null` keeps it closed. */
  initial: ReadonlyArray<string> | null;
  onClose: () => void;
}

/**
 * Before a backup file downloads, lists every profile to put in it. The
 * button that opened the dialog picks the first choice: the active profile,
 * the selected profiles, or all of them.
 */
export function ProfileExportDialog(props: ProfileExportDialogProps) {
  return (
    <AlertDialog
      open={props.initial !== null}
      onOpenChange={(open) => {
        if (!open) props.onClose();
      }}
    >
      {props.initial && (
        <ProfileExportDialogContent
          initial={props.initial}
          onClose={props.onClose}
        />
      )}
    </AlertDialog>
  );
}

function ProfileExportDialogContent(props: {
  initial: ReadonlyArray<string>;
  onClose: () => void;
}) {
  const t = useTranslations("profile");
  const profiles = useProfileStore((state) => state.profiles);
  const [checked, setChecked] = useState(props.initial);
  const [busy, setBusy] = useState(false);
  const picked = A.filter(profiles, (profile) =>
    A.includes(checked, profile.id),
  );
  const count = A.length(picked);
  const allChecked = count === A.length(profiles);

  function toggle(id: string, next: boolean) {
    setChecked(
      next ? A.append(checked, id) : A.reject(checked, (item) => item === id),
    );
  }

  function fileName(): string {
    return pipe(
      A.head(picked),
      O.match(
        (profile) =>
          count === 1
            ? profileLabelOf(profile, t("guest"))
            : backupBaseName(new Date()),
        () => backupBaseName(new Date()),
      ),
    );
  }

  async function download() {
    setBusy(true);
    try {
      const file = await buildProfilesBackup(picked, fileName());
      if (await triggerDownload(file, file.name)) {
        toast.success(t("backupSaved"));
        props.onClose();
      }
    } catch {
      toast.error(t("backupFailed"));
    } finally {
      setBusy(false);
    }
  }

  return (
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>{t("export.title")}</AlertDialogTitle>
        <AlertDialogDescription>
          {t("export.description")}
        </AlertDialogDescription>
      </AlertDialogHeader>

      <AlertDialogPanel className="flex flex-col gap-2">
        {A.length(profiles) > 1 && (
          <div className="flex items-center justify-between">
            <span className="text-xs text-muted-foreground" aria-live="polite">
              {t("select.count", { count })}
            </span>
            <Button
              variant="ghost"
              size="sm"
              onClick={() =>
                setChecked(
                  allChecked ? [] : A.map(profiles, (profile) => profile.id),
                )
              }
            >
              {allChecked ? t("export.none") : t("export.all")}
            </Button>
          </div>
        )}
        <ProfilePickList count={A.length(profiles)}>
          {profiles.map((profile) => (
            <ProfileExportRow
              key={profile.id}
              profile={profile}
              checked={A.includes(checked, profile.id)}
              onCheckedChange={(next) => toggle(profile.id, next)}
            />
          ))}
        </ProfilePickList>
      </AlertDialogPanel>

      <AlertDialogFooter>
        <AlertDialogCancel>{t("export.cancel")}</AlertDialogCancel>
        <AlertDialogAction
          disabled={busy || count === 0}
          onClick={() => void download()}
        >
          {busy ? <Spinner /> : <DownloadSimpleIcon data-icon="inline-start" />}
          {t("export.download", { count })}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  );
}
