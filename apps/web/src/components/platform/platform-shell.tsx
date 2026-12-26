import {
  Sidebar,
  SidebarFooter,
  SidebarInset,
  useSidebar,
} from "@lanjut/ui/components/sidebar";
import { type PropsWithChildren, useEffect, useRef } from "react";
import { APP_NAVIGATE_EVENT } from "@/components/platform/platform-app-router";
import { PlatformDatabaseNotice } from "@/components/platform/platform-database-notice";
import { PlatformFeedbackSheet } from "@/components/platform/platform-feedback-sheet";
import { PlatformLibraryMemory } from "@/components/platform/platform-library-memory";
import { PlatformNavbar } from "@/components/platform/platform-navbar";
import { PlatformOfflineCache } from "@/components/platform/platform-offline-cache";
import { PlatformSidebar } from "@/components/platform/platform-sidebar";
import { PlatformSidebarAssistant } from "@/components/platform/platform-sidebar-assistant";
import { PlatformSidebarLayout } from "@/components/platform/platform-sidebar-layout";
import { PlatformSidebarProvider } from "@/components/platform/platform-sidebar-provider";
import { PlatformSidebarSettings } from "@/components/platform/platform-sidebar-settings";
import { PlatformWindowSync } from "@/components/platform/platform-window-sync";
import { ProfileConflictNotice } from "@/components/profile/profile-conflict-notice";
import { ProfileSettings } from "@/components/profile/profile-settings";
import { TourProvider } from "@/components/tour/tour-provider";
import { IS_DESKTOP } from "@/lib/build-target";

/** The chrome every platform page shares: sidebar, navbar, tours, feedback. */
export function PlatformShell(props: PropsWithChildren) {
  const panel = useRef<HTMLDivElement>(null);

  // A page enters with a short rise only after a move inside the app. On a
  // document load the static shell already drew the page, so it stays still.
  useEffect(() => {
    function markNavigated() {
      panel.current?.setAttribute("data-navigated", "");
    }
    window.addEventListener(APP_NAVIGATE_EVENT, markNavigated);
    return () => window.removeEventListener(APP_NAVIGATE_EVENT, markNavigated);
  }, []);

  return (
    <TourProvider>
      <PlatformSidebarProvider>
        <PlatformSidebarLayout sidebar={<PlatformShellSidebar />}>
          {/* min-w-0 lets this flex-1 region shrink instead of being forced wide
                by its content (e.g. a long custom-section title), which otherwise
                pushes the layout past the viewport. The fixed height makes the
                second row a definite track, so each page scrolls inside it. */}
          <SidebarInset className="grid h-full min-w-0 grid-rows-[auto_minmax(0,1fr)] overflow-hidden">
            <PlatformNavbar />
            <div
              ref={panel}
              data-app-panel
              className="grid min-h-0 min-w-0 grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)] overflow-hidden bg-background"
            >
              {props.children}
            </div>
          </SidebarInset>
        </PlatformSidebarLayout>

        <PlatformShellSheet />

        <ProfileSettings />
        <PlatformDatabaseNotice />
        <PlatformLibraryMemory />
        <PlatformOfflineCache />
        <PlatformWindowSync />
        <ProfileConflictNotice />

        {/* The desktop app files feedback through a hosted window, so this
            never opens there and its bot-check widget cannot run on its origin. */}
        {!IS_DESKTOP && <PlatformFeedbackSheet />}
      </PlatformSidebarProvider>
    </TourProvider>
  );
}

function PlatformShellSidebar() {
  return (
    <>
      <PlatformSidebar />
      <SidebarFooter>
        {IS_DESKTOP && <PlatformSidebarAssistant />}
        <PlatformSidebarSettings />
      </SidebarFooter>
    </>
  );
}

/** Below md the sidebar is the shadcn sheet, and the panel stays out. */
function PlatformShellSheet() {
  const { isMobile } = useSidebar();
  if (!isMobile) return null;
  return (
    <Sidebar variant="inset" collapsible="icon">
      <PlatformShellSidebar />
    </Sidebar>
  );
}
