import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
  usePanelRef,
} from "@lanjut/ui/components/resizable";
import { Sidebar, useSidebar } from "@lanjut/ui/components/sidebar";
import {
  type ReactNode,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";
import {
  currentSidebarBounds,
  type SidebarBounds,
  sidebarBounds,
  sidebarHandleMove,
} from "@/lib/sidebar-width";
import { useSidebarStore } from "@/lib/store";
import { isSidebarSheet } from "@/lib/store/sidebar-store";

const SIDEBAR_PANEL = "sidebar";
// The icon rail. The handle beside it draws the 1px line.
const COLLAPSED_SIZE = "3rem";
// A little longer than the 200ms of the width in globals.css.
const TOGGLE_MS = 300;
const BUILD_BOUNDS = sidebarBounds(1440, 16);

function subscribeResize(onChange: () => void) {
  window.addEventListener("resize", onChange);
  return () => window.removeEventListener("resize", onChange);
}

function readViewport(): number {
  return window.innerWidth;
}

function useSidebarBounds(): SidebarBounds {
  const viewport = useSyncExternalStore(subscribeResize, readViewport, () => 0);
  if (viewport === 0) return BUILD_BOUNDS;
  return currentSidebarBounds();
}

/** The saved width held to the bounds, or the smallest width with none saved. */
function openSize(bounds: SidebarBounds): string {
  const width = useSidebarStore.getState().width ?? bounds.min;
  return `${Math.min(bounds.max, Math.max(bounds.min, width))}px`;
}

function startSize(): string {
  if (!useSidebarStore.getState().open) return COLLAPSED_SIZE;
  if (typeof window === "undefined") return `${BUILD_BOUNDS.min}px`;
  return openSize(currentSidebarBounds());
}

interface PlatformSidebarLayoutProps {
  sidebar: ReactNode;
  children: ReactNode;
}

/**
 * The sidebar and the page as two resizable panels, from md. The sidebar is
 * at least the viewport rule's width and at most a quarter of the window.
 * Below md the sidebar is the shadcn sheet, and its panel stays out.
 */
export function PlatformSidebarLayout(props: PlatformSidebarLayoutProps) {
  const { state, isMobile } = useSidebar();
  const open = useSidebarStore((store) => store.open);
  const bounds = useSidebarBounds();
  const panelRef = usePanelRef();
  const panelElement = useRef<HTMLDivElement>(null);
  const pageElement = useRef<HTMLDivElement>(null);
  const [defaultSize] = useState(startSize);

  // The store is the source of the open state: the trigger, Cmd+B, and the
  // tour change it, and the panel follows. The width eases only during a
  // toggle, so a page load, a change of the window, and a key on the handle
  // move it at once.
  useEffect(() => {
    const panel = panelRef.current;
    const element = panelElement.current;
    if (!panel || !element || open !== panel.isCollapsed()) return;
    if (!isSidebarSheet()) element.setAttribute("data-animate", "");
    if (open) {
      panel.expand();
      panel.resize(openSize(currentSidebarBounds()));
    } else {
      panel.collapse();
    }

    function settle() {
      element?.removeAttribute("data-animate");
    }
    const timer = setTimeout(settle, TOGGLE_MS);
    return () => {
      clearTimeout(timer);
      settle();
    };
  }, [open, panelRef]);

  // With no saved width, the sidebar follows the viewport rule as the window
  // changes size.
  useEffect(() => {
    const panel = panelRef.current;
    if (!panel || panel.isCollapsed()) return;
    if (useSidebarStore.getState().width !== null) return;
    panel.resize(`${bounds.min}px`);
  }, [bounds.min, panelRef]);

  // A drag past the smallest width folds the sidebar to icons, at once.
  // Below md the panel is hidden and reads as collapsed, so it is ignored.
  function onResize() {
    if (isSidebarSheet()) return;
    const store = useSidebarStore.getState();
    const collapsed = panelRef.current?.isCollapsed() ?? false;
    if (collapsed === store.open) store.setOpen(!collapsed);
  }

  // Only a width the person chose is saved. Until then the sidebar keeps
  // following the viewport rule. A drag has set the open state in onResize by
  // now, so only a key unfolds here.
  function onLayoutChanged(
    layout: Record<string, number>,
    meta: { isUserInteraction: boolean },
  ) {
    const panel = panelRef.current;
    const sidebar = panelElement.current;
    const page = pageElement.current;
    if (!meta.isUserInteraction || !panel || !sidebar || !page) return;

    const store = useSidebarStore.getState();
    const move = sidebarHandleMove({
      open: store.open,
      collapsed: panel.isCollapsed(),
      share: layout[SIDEBAR_PANEL],
      total: sidebar.offsetWidth + page.offsetWidth,
    });
    if (move.kind === "width") {
      store.setWidth(move.width);
      return;
    }
    const open = move.kind === "unfold";
    if (open !== store.open) store.setOpen(open);
    // The panel library is still reporting this move, so the next one waits.
    if (open) {
      queueMicrotask(() => panel.resize(openSize(currentSidebarBounds())));
    }
  }

  return (
    <div className="h-svh min-w-0 flex-1">
      <ResizablePanelGroup onLayoutChanged={onLayoutChanged}>
        <ResizablePanel
          id={SIDEBAR_PANEL}
          data-sidebar-panel=""
          panelRef={panelRef}
          elementRef={panelElement}
          defaultSize={defaultSize}
          minSize={`${bounds.min}px`}
          maxSize={`${bounds.max}px`}
          collapsible
          collapsedSize={COLLAPSED_SIZE}
          groupResizeBehavior="preserve-pixel-size"
          onResize={onResize}
          style={{ overflow: "clip" }}
        >
          <div
            data-slot="sidebar"
            data-state={state}
            data-collapsible={state === "collapsed" ? "icon" : ""}
            data-variant="sidebar"
            data-side="left"
            className="group peer h-full text-sidebar-foreground"
          >
            <Sidebar collapsible="none" className="w-full">
              {!isMobile && props.sidebar}
            </Sidebar>
          </div>
        </ResizablePanel>

        <ResizableHandle
          data-sidebar-handle=""
          className="bg-sidebar-border transition-colors after:w-2 focus-visible:bg-foreground/25 focus-visible:ring-0 data-[separator=active]:bg-foreground/25 data-[separator=hover]:bg-foreground/15"
        />

        <ResizablePanel
          id="page"
          elementRef={pageElement}
          style={{ overflow: "clip" }}
        >
          {props.children}
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}
