import { SidebarProvider, useSidebar } from "@lanjut/ui/components/sidebar";
import { type CSSProperties, type ReactNode, useEffect } from "react";
import { SIDEBAR_WIDTH_VARS } from "@/lib/sidebar-width";
import { useSidebarStore } from "@/lib/store";

const SIDEBAR_STYLE = SIDEBAR_WIDTH_VARS as CSSProperties;

export function PlatformSidebarProvider(props: { children: ReactNode }) {
  const open = useSidebarStore((state) => state.open);
  const setOpen = useSidebarStore((state) => state.setOpen);

  useEffect(() => {
    void useSidebarStore.persist.rehydrate();
  }, []);

  return (
    <SidebarProvider open={open} onOpenChange={setOpen} style={SIDEBAR_STYLE}>
      <SidebarMobileBridge />
      {props.children}
    </SidebarProvider>
  );
}

// The shadcn provider keeps the mobile sheet state internal; registering its
// setter lets non-React callers (the tour) drive it through the store.
function SidebarMobileBridge() {
  const { setOpenMobile } = useSidebar();

  useEffect(() => {
    useSidebarStore.getState().registerMobileControl(setOpenMobile);
    return () => useSidebarStore.getState().registerMobileControl(null);
  }, [setOpenMobile]);

  return null;
}
