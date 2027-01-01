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
 * hand over without a jump. A cover letter has the same frame, over its own
 * fields. The side panel shows from the `xl` breakpoint, as
 * `MEDIA_XL` sets it, at the width `EditorSidebar` opens with; below it, the
 * Edit button that opens the sheet.
 */
export function EditorWorkspaceSkeleton(props: {
  /** What the Content tab shows. The default is the section rows of a résumé. */
  content?: ReactNode;
}) {
  return (
    <div className="flex h-full min-h-0 overflow-clip">
      <div className="flex min-w-0 flex-1 flex-col">
        <ResumeTabStrip surface="desk" />
        <div className="relative min-h-0 flex-1 overflow-clip bg-muted px-6 pt-10">
          <EditorPreviewSkeleton />
          <EditorDock>
            <EditorFloatingBar>
              <EditorReadinessSkeleton />
              <EditorIconButtonSkeleton />
              <EditorIconButtonSkeleton />
              <Separator
                orientation="vertical"
                className="mx-1 h-4 self-center"
              />
              <EditorIconButtonSkeleton />
            </EditorFloatingBar>
            <Skeleton className="col-start-3 h-10 w-17 justify-self-end bg-foreground/10 xl:hidden" />
          </EditorDock>
        </div>
      </div>

      <div className="hidden w-px shrink-0 items-center justify-center bg-border xl:flex">
        <div className="h-6 w-1 shrink-0 rounded-lg bg-border" />
      </div>

      <div className="hidden w-[clamp(22rem,29vw,28rem)] shrink-0 xl:block">
        <EditorSidebarSkeleton>
          {props.content ?? <EditorSectionListSkeleton />}
        </EditorSidebarSkeleton>
      </div>
    </div>
  );
}
