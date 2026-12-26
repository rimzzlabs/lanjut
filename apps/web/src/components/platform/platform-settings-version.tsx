import { isLocale, localizePath, routing } from "@lanjut/i18n/routing";
import { Badge } from "@lanjut/ui/components/badge";
import { buttonVariants } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { ArrowUpRightIcon, NewspaperIcon } from "@phosphor-icons/react";
import { useLocale, useTranslations } from "use-intl";
import { IS_DESKTOP } from "@/lib/build-target";
import { LATEST_CHANGELOG_VERSION } from "@/lib/changelog";
import { CHANGELOG_PATHNAME } from "@/lib/routes";
import { SITE } from "@/lib/site";
import { useUpdaterStore } from "@/lib/store";
import { ExternalLink } from "../shared/external-link";
import { PlatformSettingsTile } from "./platform-settings-tile";

const CHANGELOG_LINK = cn(
  buttonVariants({ variant: "ghost" }),
  "w-full justify-start",
);

/**
 * The head of the settings popover: the version that runs, marked Latest in
 * the desktop app when its last update check found nothing newer.
 */
export function PlatformSettingsVersion() {
  const t = useTranslations("platform.sidebar");
  const latestVersion = useUpdaterStore((state) => state.latestVersion);
  const isLatest = IS_DESKTOP && latestVersion === LATEST_CHANGELOG_VERSION;

  return (
    <div className="flex items-center gap-2 p-3">
      <PlatformSettingsTile />
      {isLatest && <Badge variant="secondary">{t("latest")}</Badge>}
    </div>
  );
}

/** The way to the public changelog. */
export function PlatformSettingsChangelogLink(props: { onDone: () => void }) {
  const t = useTranslations("platform.sidebar");
  const current = useLocale();
  const locale = isLocale(current) ? current : routing.defaultLocale;

  // The desktop app holds no public page, so its link opens the website.
  const path = localizePath(CHANGELOG_PATHNAME, locale);
  const href = IS_DESKTOP ? `${SITE.url}${path}` : path;

  return (
    <ExternalLink href={href} className={CHANGELOG_LINK} onClick={props.onDone}>
      <NewspaperIcon data-icon="inline-start" />
      {t("changelog")}
      <ArrowUpRightIcon className="ml-auto text-muted-foreground" />
    </ExternalLink>
  );
}
