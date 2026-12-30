import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { Fragment, type ReactNode } from "react";
import { useOpenState } from "@/hooks/use-open-document";
import { EditorDock, EditorFloatingBar } from "./editor-floating-bar";

interface PaperDeskProps {
  children: ReactNode;
  /** What the floating bar holds. */
  bar: ReactNode;
  /** The button that opens the edit sheet, beside the floating bar. */
  edit?: ReactNode;
}

/**
 * The paper on its desk, under a floating bar that stays in place while the
 * pages scroll. The desk's bottom padding clears the bar. The band above the
 * scroll box keeps the desk's color under the active tab, so the paper never
 * scrolls up against it. The bar stays on a switch to another document, and its
 * popovers start closed.
 */
export function PaperDesk(props: PaperDeskProps) {
  const openId = useOpenState((state) => state.open?.id);

  return (
    <div id="tour-editor-preview" className="relative h-full bg-muted pt-2">
      <ScrollArea className="h-full">
        <div data-paper-desk className="min-h-screen bg-muted px-6 pt-8 pb-24">
          {props.children}
        </div>
      </ScrollArea>
      <EditorDock>
        <EditorFloatingBar>
          <Fragment key={openId}>{props.bar}</Fragment>
        </EditorFloatingBar>
        {props.edit}
      </EditorDock>
    </div>
  );
}
