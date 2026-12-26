import { GearSixIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { LATEST_CHANGELOG_VERSION } from "@/lib/changelog";

/**
 * The settings block, as the sidebar footer and the popover head both show
 * it: a gear tile, the word Settings, and the version that runs.
 */
export function PlatformSettingsTile() {
  const t = useTranslations("platform.sidebar");

  return (
    <>
      <span className="flex size-8 shrink-0 items-center justify-center rounded-md bg-primary text-primary-foreground">
        <GearSixIcon weight="bold" className="size-4" />
      </span>
      <span className="grid flex-1 text-left leading-tight">
        <span className="truncate text-sm font-medium">{t("settings")}</span>
        <span className="truncate text-xs text-muted-foreground tabular-nums">
          {t("version", { version: LATEST_CHANGELOG_VERSION })}
        </span>
      </span>
    </>
  );
}
