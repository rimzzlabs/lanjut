import { SidebarContent, useSidebar } from "@lanjut/ui/components/sidebar";
import { useEffect } from "react";
import { useTranslations } from "use-intl";
import { useWorkspaceView } from "@/hooks/use-workspace-view";
import { APP_NAVIGATE_EVENT } from "./platform-app-router";
import { PlatformSidebarBack } from "./platform-sidebar-back";
import { PlatformSidebarHeader } from "./platform-sidebar-header";
import { PlatformSidebarOther } from "./platform-sidebar-other";
import { PlatformSidebarPlatform } from "./platform-sidebar-platform";
import { PlatformSidebarResume } from "./platform-sidebar-resume";
import { PlatformSidebarSupport } from "./platform-sidebar-support";

export function PlatformSidebar() {
  const t = useTranslations("platform.sidebar");
  const { setOpenMobile } = useSidebar();
  const inEditor = useWorkspaceView() === "editor";

  // On a phone the sidebar is a sheet. A page load used to close it; a move
  // inside the app keeps the shell, so it closes when the router moves.
  useEffect(() => {
    function close() {
      setOpenMobile(false);
    }
    window.addEventListener(APP_NAVIGATE_EVENT, close);
    return () => window.removeEventListener(APP_NAVIGATE_EVENT, close);
  }, [setOpenMobile]);

  return (
    <SidebarContent>
      {/* In the editor the sidebar holds only the way back and the résumés,
          so the person stays on the one they edit. */}
      <nav aria-label={t("label")} className="flex flex-1 flex-col gap-2">
        <PlatformSidebarHeader />
        {inEditor ? <PlatformSidebarBack /> : <PlatformSidebarPlatform />}
        {inEditor && <PlatformSidebarResume />}
        <PlatformSidebarOther />
        {!inEditor && <PlatformSidebarSupport />}
      </nav>
    </SidebarContent>
  );
}
