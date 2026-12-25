import {
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@lanjut/ui/components/sidebar";
import { ArrowLeftIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { Link } from "@/i18n/navigation";
import { EDITOR_PATHNAME } from "@/lib/routes";

/** The way out of the editor, in place of the page links. */
export function PlatformSidebarBack() {
  const t = useTranslations("platform.sidebar");

  return (
    <SidebarGroup>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton
            tooltip={t("backToDashboard")}
            render={<Link href={EDITOR_PATHNAME} />}
          >
            <ArrowLeftIcon /> {t("backToDashboard")}
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarGroup>
  );
}
