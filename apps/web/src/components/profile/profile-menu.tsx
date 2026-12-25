import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { Separator } from "@lanjut/ui/components/separator";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { Spinner } from "@lanjut/ui/components/spinner";
import { A } from "@mobily/ts-belt";
import {
  ArrowsLeftRightIcon,
  TrayArrowDownIcon,
  TrayArrowUpIcon,
  UserPlusIcon,
} from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useHydrateProfiles } from "@/hooks/use-hydrate-profiles";
import { useProfileLabel } from "@/hooks/use-profile-label";
import {
  selectActiveProfile,
  selectCanDeleteProfile,
  useProfileSettingsStore,
  useProfileStore,
} from "@/lib/store";
import { ProfileAvatar } from "./profile-avatar";
import { ProfileDeleteDialog } from "./profile-delete-dialog";
import { ProfileExportDialog } from "./profile-export-dialog";
import { ProfileMenuCurrent } from "./profile-menu-current";
import { ProfileMenuSwitch } from "./profile-menu-switch";
import { ProfileRestoreDialog } from "./profile-restore-dialog";
import { ProfileRestoreInput } from "./profile-restore-input";
import { useProfileRestore } from "./use-profile-restore";

/**
 * The active profile in the top bar, as its avatar with a switch badge, the
 * same 36px as the GitHub button beside it. It opens a popover: the active
 * profile in full, the other profiles to switch to, a new profile, and the
 * backup of every profile and its restore.
 */
export function ProfileMenu() {
  useHydrateProfiles();
  const t = useTranslations("profile");
  const profile = useProfileStore(selectActiveProfile);
  const openAt = useProfileSettingsStore((state) => state.openAt);
  const label = useProfileLabel(profile);
  const status = useProfileStore((state) => state.status);
  const [open, setOpen] = useState(false);
  const [deleting, setDeleting] = useState<ReadonlyArray<string>>([]);
  const [exporting, setExporting] = useState<ReadonlyArray<string> | null>(
    null,
  );
  const restore = useProfileRestore();
  const canDelete = useProfileStore(selectCanDeleteProfile);
  const profiles = useProfileStore((state) => state.profiles);

  // Until the profiles load, the guest's initial would show and then swap.
  if (status === "idle" || status === "loading") {
    return <Skeleton className="size-9 rounded-full" />;
  }

  function close() {
    setOpen(false);
  }

  // The dialogs live outside the popover, which closes first.
  function askDelete(ids: ReadonlyArray<string>) {
    close();
    setDeleting(ids);
  }

  function askExport(ids: ReadonlyArray<string>) {
    close();
    setExporting(ids);
  }

  return (
    <>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger
          render={
            <Button
              id="tour-profile-menu"
              variant="ghost"
              size="icon"
              className="relative rounded-full p-0"
            />
          }
        >
          <ProfileAvatar profile={profile} className="size-9" />
          <span
            aria-hidden
            className="absolute -right-0.5 -bottom-0.5 flex size-4 items-center justify-center rounded-full bg-background text-foreground ring-1 ring-border"
          >
            <ArrowsLeftRightIcon weight="bold" className="size-2.5" />
          </span>
          <span className="sr-only">{t("menuLabel", { name: label })}</span>
        </PopoverTrigger>

        <PopoverContent align="end" sideOffset={8} className="w-80 gap-0 p-0">
          <PopoverTitle className="sr-only">{label}</PopoverTitle>
          <ProfileMenuCurrent
            profile={profile}
            onDone={close}
            onDelete={canDelete ? () => askDelete([profile.id]) : undefined}
            onExport={() => askExport([profile.id])}
          />
          <ProfileMenuSwitch
            onDone={close}
            onDelete={askDelete}
            onExport={askExport}
          />
          <Separator />
          <div className="flex flex-col p-1.5">
            <Button
              variant="ghost"
              className="w-full justify-start"
              onClick={() => {
                close();
                openAt("new");
              }}
            >
              <UserPlusIcon data-icon="inline-start" />
              {t("addProfile")}
            </Button>
            {A.length(profiles) > 1 && (
              <Button
                variant="ghost"
                className="w-full justify-start"
                onClick={() => askExport(A.map(profiles, (item) => item.id))}
              >
                <TrayArrowDownIcon data-icon="inline-start" />
                {t("backupAll")}
              </Button>
            )}
            <Button
              variant="ghost"
              className="w-full justify-start"
              disabled={restore.busy}
              onClick={() => {
                close();
                restore.pick();
              }}
            >
              {restore.busy ? (
                <Spinner data-icon="inline-start" />
              ) : (
                <TrayArrowUpIcon data-icon="inline-start" />
              )}
              {t("restore.button")}
            </Button>
          </div>
        </PopoverContent>
      </Popover>
      <ProfileExportDialog
        initial={exporting}
        onClose={() => setExporting(null)}
      />
      <ProfileRestoreInput restore={restore} />
      <ProfileRestoreDialog restore={restore} />
      <ProfileDeleteDialog
        ids={deleting}
        onOpenChange={(next) => !next && setDeleting([])}
      />
    </>
  );
}
