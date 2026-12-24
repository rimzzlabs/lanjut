import {
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@lanjut/ui/components/sidebar";
import { S } from "@mobily/ts-belt";
import {
  IdentificationCardIcon,
  LayoutIcon,
  SquaresFourIcon,
} from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useWorkspaceView } from "@/hooks/use-workspace-view";
import { Link, usePathname } from "@/i18n/navigation";
import {
  EDITOR_PATHNAME,
  PROFILE_PATHNAME,
  TEMPLATE_PATHNAME,
} from "@/lib/routes";
import {
  ACTIVE_MARK_BUTTON,
  PlatformSidebarActiveMark,
} from "./platform-sidebar-active-mark";
import { PlatformSidebarCollapsedCreate } from "./platform-sidebar-collapsed-create";

export function PlatformSidebarPlatform() {
  const pathname = usePathname();
  const view = useWorkspaceView();
  const t = useTranslations("platform.sidebar");
  const tp = useTranslations("profile");
  const onLibrary =
    view === "library" && S.startsWith(pathname, EDITOR_PATHNAME);
  const onTemplates = S.startsWith(pathname, TEMPLATE_PATHNAME);
  const onProfiles = S.startsWith(pathname, PROFILE_PATHNAME);

  return (
    <SidebarGroup id="tour-sidebar-nav">
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton
            isActive={onLibrary}
            tooltip={t("dashboard")}
            className={ACTIVE_MARK_BUTTON}
            render={<Link href={EDITOR_PATHNAME} />}
          >
            {onLibrary && <PlatformSidebarActiveMark />}
            <LayoutIcon /> {t("dashboard")}
          </SidebarMenuButton>
        </SidebarMenuItem>
        <SidebarMenuItem>
          <SidebarMenuButton
            isActive={onTemplates}
            tooltip={t("browseTemplate")}
            className={ACTIVE_MARK_BUTTON}
            render={<Link href={TEMPLATE_PATHNAME} />}
          >
            {onTemplates && <PlatformSidebarActiveMark />}
            <SquaresFourIcon /> {t("browseTemplate")}
          </SidebarMenuButton>
        </SidebarMenuItem>
        <SidebarMenuItem>
          <SidebarMenuButton
            isActive={onProfiles}
            tooltip={tp("profiles")}
            className={ACTIVE_MARK_BUTTON}
            render={<Link href={PROFILE_PATHNAME} />}
          >
            {onProfiles && <PlatformSidebarActiveMark />}
            <IdentificationCardIcon /> {tp("profiles")}
          </SidebarMenuButton>
        </SidebarMenuItem>
        <PlatformSidebarCollapsedCreate />
      </SidebarMenu>
    </SidebarGroup>
  );
}
