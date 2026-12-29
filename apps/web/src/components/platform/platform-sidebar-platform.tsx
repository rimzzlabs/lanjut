import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@lanjut/ui/components/sidebar";
import { S } from "@mobily/ts-belt";
import { KanbanIcon, LayoutIcon, SquaresFourIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useWorkspaceView } from "@/hooks/use-workspace-view";
import { Link, usePathname } from "@/i18n/navigation";
import {
  TEMPLATE_PATHNAME,
  TRACKER_PATHNAME,
  WORKSPACE_PATHNAME,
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
  const onWorkspace = S.startsWith(pathname, WORKSPACE_PATHNAME);
  const onTemplates = S.startsWith(pathname, TEMPLATE_PATHNAME);
  const onTracker = S.startsWith(pathname, TRACKER_PATHNAME);
  // In the editor the link names the section, and the page is the résumé's tab.
  const workspaceCurrent = view === "editor" ? "true" : "page";

  return (
    <SidebarGroup id="tour-sidebar-nav">
      <SidebarGroupLabel>{t("pages")}</SidebarGroupLabel>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton
            isActive={onWorkspace}
            aria-current={onWorkspace ? workspaceCurrent : undefined}
            tooltip={t("workspace")}
            className={ACTIVE_MARK_BUTTON}
            render={<Link href={WORKSPACE_PATHNAME} />}
          >
            {onWorkspace && <PlatformSidebarActiveMark />}
            <LayoutIcon /> {t("workspace")}
          </SidebarMenuButton>
        </SidebarMenuItem>
        <SidebarMenuItem>
          <SidebarMenuButton
            isActive={onTemplates}
            aria-current={onTemplates ? "page" : undefined}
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
            isActive={onTracker}
            aria-current={onTracker ? "page" : undefined}
            tooltip={t("tracker")}
            className={ACTIVE_MARK_BUTTON}
            render={<Link href={TRACKER_PATHNAME} />}
          >
            {onTracker && <PlatformSidebarActiveMark />}
            <KanbanIcon /> {t("tracker")}
          </SidebarMenuButton>
        </SidebarMenuItem>
        <PlatformSidebarCollapsedCreate />
      </SidebarMenu>
    </SidebarGroup>
  );
}
