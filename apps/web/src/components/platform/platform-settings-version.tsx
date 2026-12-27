import { isLocale, localizePath, routing } from "@lanjut/i18n/routing";
import { buttonVariants } from "@lanjut/ui/components/button";
import { cn } from "@lanjut/ui/lib/utils";
import { ArrowUpRightIcon, NewspaperIcon } from "@phosphor-icons/react";
import { useLocale, useTranslations } from "use-intl";
import { CHANGELOG_PATHNAME } from "@/lib/routes";
import { ExternalLink } from "../shared/external-link";
import { PlatformSettingsTile } from "./platform-settings-tile";

const CHANGELOG_LINK = cn(
  buttonVariants({ variant: "ghost" }),
  "w-full justify-start",
);

/** The head of the settings popover: the version that runs. */
export function PlatformSettingsVersion() {
  return (
    <div className="flex items-center gap-2 p-3">
      <PlatformSettingsTile />
    </div>
  );
}

/** The way to the public changelog. */
export function PlatformSettingsChangelogLink(props: { onDone: () => void }) {
  const t = useTranslations("platform.sidebar");
  const current = useLocale();
  const locale = isLocale(current) ? current : routing.defaultLocale;

  const href = localizePath(CHANGELOG_PATHNAME, locale);

  return (
    <ExternalLink href={href} className={CHANGELOG_LINK} onClick={props.onDone}>
      <NewspaperIcon data-icon="inline-start" />
      {t("changelog")}
      <ArrowUpRightIcon className="ml-auto text-muted-foreground" />
    </ExternalLink>
  );
}
