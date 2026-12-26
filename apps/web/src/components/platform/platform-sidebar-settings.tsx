import { Button } from "@lanjut/ui/components/button";
import {
  Popover,
  PopoverContent,
  PopoverTitle,
  PopoverTrigger,
} from "@lanjut/ui/components/popover";
import { Separator } from "@lanjut/ui/components/separator";
import {
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@lanjut/ui/components/sidebar";
import {
  DotsThreeVerticalIcon,
  SlidersHorizontalIcon,
} from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useProfileSettingsStore } from "@/lib/store/profile-settings-store";
import { PlatformSettingsPreferences } from "./platform-settings-preferences";
import { PlatformSettingsSupport } from "./platform-settings-support";
import { PlatformSettingsTile } from "./platform-settings-tile";
import {
  PlatformSettingsChangelogLink,
  PlatformSettingsVersion,
} from "./platform-settings-version";

/**
 * The settings at the foot of the sidebar, as one large block like a user
 * block. It opens a popover: the version and the changelog, dark theme and
 * language, the way to the other settings, and the donation links.
 */
export function PlatformSidebarSettings() {
  const t = useTranslations("platform.sidebar");
  const { isMobile } = useSidebar();
  const openAt = useProfileSettingsStore((state) => state.openAt);
  const [open, setOpen] = useState(false);

  function close() {
    setOpen(false);
  }

  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <Popover open={open} onOpenChange={setOpen}>
          <PopoverTrigger
            render={
              <SidebarMenuButton
                size="lg"
                tooltip={t("settings")}
                className="data-popup-open:bg-sidebar-accent data-popup-open:text-sidebar-accent-foreground"
              />
            }
          >
            <PlatformSettingsTile />
            <DotsThreeVerticalIcon
              weight="bold"
              className="ml-auto size-4 text-muted-foreground"
            />
          </PopoverTrigger>
          <PopoverContent
            side={isMobile ? "top" : "right"}
            align="end"
            sideOffset={8}
            className="w-80 gap-0 p-0"
          >
            <PopoverTitle className="sr-only">{t("settings")}</PopoverTitle>
            <PlatformSettingsVersion />
            <Separator />
            <div className="flex flex-col p-1.5">
              <PlatformSettingsPreferences />
              <Button
                variant="ghost"
                className="w-full justify-start"
                onClick={() => {
                  close();
                  openAt("preferences");
                }}
              >
                <SlidersHorizontalIcon data-icon="inline-start" />
                {t("moreSettings")}
              </Button>
              <PlatformSettingsChangelogLink onDone={close} />
            </div>
            <Separator />
            <PlatformSettingsSupport />
          </PopoverContent>
        </Popover>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}
