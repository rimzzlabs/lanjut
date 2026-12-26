import { Button } from "@lanjut/ui/components/button";
import { Spinner } from "@lanjut/ui/components/spinner";
import { TrayArrowUpIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import type { ProfileRestore } from "@/components/profile/use-profile-restore";

interface PlatformLibraryRestoreProps {
  restore: ProfileRestore;
  /** A file is over the drop area. */
  dragging: boolean;
}

/**
 * The quiet offer under the start actions on a device with nothing saved: a
 * person who used Lanjut on another device restores their backup file, by
 * the link or by a drop anywhere on the empty state.
 */
export function PlatformLibraryRestore(props: PlatformLibraryRestoreProps) {
  const t = useTranslations("platform.emptyState");

  if (props.dragging) {
    return (
      <p className="text-sm font-medium text-primary-ink">{t("restoreDrop")}</p>
    );
  }

  return (
    <p className="flex flex-wrap items-center justify-center gap-x-1.5 text-sm text-muted-foreground">
      {t("restoreTitle")}
      <Button
        variant="link"
        className="h-auto gap-1 p-0"
        disabled={props.restore.busy}
        onClick={props.restore.pick}
      >
        {props.restore.busy ? (
          <Spinner data-icon="inline-start" />
        ) : (
          <TrayArrowUpIcon data-icon="inline-start" />
        )}
        {t("restoreButton")}
      </Button>
    </p>
  );
}
