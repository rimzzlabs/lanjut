import {
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@lanjut/ui/components/sidebar";
import { ArrowLeftIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { Link } from "@/i18n/navigation";
import { WORKSPACE_PATHNAME } from "@/lib/routes";

/** The way from the editor back to the library. The icon rail and the phone sheet keep it. */
export function PlatformSidebarBack() {
  const t = useTranslations("platform.sidebar");

  return (
    <SidebarGroup>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton
            tooltip={t("backToWorkspace")}
            render={<Link href={WORKSPACE_PATHNAME} />}
          >
            <ArrowLeftIcon /> {t("backToWorkspace")}
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarGroup>
  );
}
