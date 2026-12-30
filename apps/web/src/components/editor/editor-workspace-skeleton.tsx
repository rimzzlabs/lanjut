import { Separator } from "@lanjut/ui/components/separator";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import type { ReactNode } from "react";
import { EditorDock, EditorFloatingBar } from "./editor-floating-bar";
import { EditorPreviewSkeleton } from "./editor-preview-skeleton";
import { EditorReadinessSkeleton } from "./editor-readiness/editor-readiness-skeleton";
import { EditorSectionListSkeleton } from "./editor-sections/ed-section-list-skeleton";
import {
  EditorIconButtonSkeleton,
  EditorSidebarSkeleton,
} from "./editor-sidebar-skeleton";
import { ResumeTabStrip } from "./resume-tabs/resume-tab-strip";

/**
 * The editor while its code loads. `EditorPanels` shows the same strip, blank
 * sheet, floating bar, and section rows while it reads the résumé, so the two
 * hand over without a jump.
 */
export function EditorWorkspaceSkeleton() {
  return (
    <EditorFrameSkeleton
      strip={<ResumeTabStrip surface="desk" />}
      bar={
        <>
          <EditorReadinessSkeleton />
          <EditorIconButtonSkeleton />
          <EditorIconButtonSkeleton />
          <Separator orientation="vertical" className="mx-1 h-4 self-center" />
          <EditorIconButtonSkeleton />
        </>
      }
      panel={
        <EditorSidebarSkeleton
          tabs={["content", "layout", "styling", "document"]}
        >
          <EditorSectionListSkeleton />
        </EditorSidebarSkeleton>
      }
    />
  );
}

/**
 * The editor of either document while it loads. The side panel shows from the
 * `xl` breakpoint, as `MEDIA_XL` sets it, at the width `EditorSidebar` opens
 * with; below it, the Edit button that opens the sheet.
 */
export function EditorFrameSkeleton(props: {
  strip: ReactNode;
  bar: ReactNode;
  panel: ReactNode;
}) {
  return (
    <div className="flex h-full min-h-0 overflow-clip">
      <div className="flex min-w-0 flex-1 flex-col">
        {props.strip}
        <div className="relative min-h-0 flex-1 overflow-clip bg-muted px-6 pt-10">
          <EditorPreviewSkeleton />
          <EditorDock>
            <EditorFloatingBar>{props.bar}</EditorFloatingBar>
            <Skeleton className="col-start-3 h-10 w-17 justify-self-end bg-foreground/10 xl:hidden" />
          </EditorDock>
        </div>
      </div>

      <div className="hidden w-px shrink-0 items-center justify-center bg-border xl:flex">
        <div className="h-6 w-1 shrink-0 rounded-lg bg-border" />
      </div>

      <div className="hidden w-[clamp(22rem,29vw,28rem)] shrink-0 xl:block">
        {props.panel}
      </div>
    </div>
  );
}
