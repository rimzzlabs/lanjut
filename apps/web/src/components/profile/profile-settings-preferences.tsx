import { Switch } from "@lanjut/ui/components/switch";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { LanguageSelect } from "@/components/shared/language-select";
import { SegmentedControl } from "@/components/shared/segmented-control";
import { IS_DESKTOP } from "@/lib/build-target";
import {
  isMotionSetting,
  useDeveloperModeStore,
  useMotionStore,
} from "@/lib/store";
import { ProfilePreferenceRow } from "./profile-preference-row";
import { ProfileSettingsAssistant } from "./profile-settings-assistant";
import { ProfileSettingsHeading } from "./profile-settings-heading";
import { ProfileThemePicker } from "./profile-theme-picker";

const MOTION_SETTINGS = ["system", "on", "off"] as const;

const MOTION_LABEL_KEYS: Record<(typeof MOTION_SETTINGS)[number], string> = {
  system: "animationSystem",
  on: "animationOn",
  off: "animationOff",
};

/**
 * Every setting of this device: theme, language, animation, Developer mode,
 * and in the desktop app the AI assistant. The sidebar popover holds the
 * first two as shortcuts.
 */
export function ProfileSettingsPreferences() {
  const t = useTranslations();
  const motion = useMotionStore((state) => state.setting);
  const setMotion = useMotionStore((state) => state.setSetting);
  const developerMode = useDeveloperModeStore((state) => state.enabled);
  const setDeveloperMode = useDeveloperModeStore((state) => state.setEnabled);

  return (
    <div className="flex flex-col gap-10">
      <div className="flex flex-col gap-4">
        <ProfileSettingsHeading
          title={t("profile.preferences")}
          description={t("profile.preferencesDescription")}
        />

        <div className="flex flex-col divide-y">
          <ProfilePreferenceRow
            stacked
            label={t("profile.theme")}
            description={t("profile.themeDescription")}
          >
            <ProfileThemePicker />
          </ProfilePreferenceRow>

          <ProfilePreferenceRow
            label={t("language.label")}
            description={t("profile.languageDescription")}
          >
            <LanguageSelect />
          </ProfilePreferenceRow>

          <ProfilePreferenceRow
            label={t("nav.animation")}
            description={t("profile.animationDescription")}
          >
            <SegmentedControl
              aria-label={t("nav.animation")}
              value={motion}
              onValueChange={(value) => {
                if (isMotionSetting(value)) setMotion(value);
              }}
              items={A.map(MOTION_SETTINGS, (value) => ({
                value,
                label: t(`nav.${MOTION_LABEL_KEYS[value]}`),
              }))}
            />
          </ProfilePreferenceRow>

          <ProfilePreferenceRow
            label={t("profile.developerMode")}
            description={t("profile.developerModeDescription")}
          >
            <Switch
              aria-label={t("profile.developerMode")}
              checked={developerMode}
              onCheckedChange={(checked) => setDeveloperMode(checked)}
            />
          </ProfilePreferenceRow>
        </div>
      </div>

      {IS_DESKTOP && <ProfileSettingsAssistant />}
    </div>
  );
}
