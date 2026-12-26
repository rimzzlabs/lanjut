import { Switch } from "@lanjut/ui/components/switch";
import { MoonIcon, TranslateIcon } from "@phosphor-icons/react";
import { useTheme } from "next-themes";
import { useTranslations } from "use-intl";
import { LanguageSelect } from "@/components/shared/language-select";
import { PlatformSettingsRow } from "./platform-settings-row";

/** The two settings people change most: dark theme and language. */
export function PlatformSettingsPreferences() {
  const t = useTranslations();
  const { resolvedTheme, setTheme } = useTheme();

  return (
    <>
      <PlatformSettingsRow
        icon={MoonIcon}
        label={t("platform.sidebar.darkTheme")}
      >
        <Switch
          aria-label={t("platform.sidebar.darkTheme")}
          checked={resolvedTheme === "dark"}
          onCheckedChange={(checked) => setTheme(checked ? "dark" : "light")}
        />
      </PlatformSettingsRow>

      <PlatformSettingsRow icon={TranslateIcon} label={t("language.label")}>
        <LanguageSelect size="sm" className="h-7" />
      </PlatformSettingsRow>
    </>
  );
}
