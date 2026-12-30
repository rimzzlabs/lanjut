import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import {
  Tabs,
  TabsContent,
  TabsIndicator,
  TabsList,
  TabsTrigger,
} from "@lanjut/ui/components/tabs";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useOpenDocument } from "@/hooks/use-open-document";
import { type EditorTab, useEditorChromeStore } from "@/lib/store";
import { EditorPanelBody } from "./editor-panel-body";
import { preloadPdfExport } from "./preload-pdf-export";

const TABS = [
  { value: "content", labelKey: "tabContent", areaId: "tour-editor-sections" },
  { value: "layout", labelKey: "tabLayout", areaId: "tour-editor-layout" },
  { value: "styling", labelKey: "tabStyling", areaId: "tour-editor-styling" },
  {
    value: "document",
    labelKey: "tabDocument",
    id: "tour-document-tab",
    areaId: "tour-editor-document",
  },
] as const;

/**
 * The tabs share the width, each with its label in the middle. A label that is
 * longer than its share takes more room before it is cut.
 */
const PANEL_TAB = "min-w-fit flex-1 px-1";

interface EditorTabPanel {
  body: ReactNode;
  /** Stands in on a slow load. */
  skeleton?: ReactNode;
  /** Names the panel for a screen reader. */
  heading?: string;
}

interface EditorTabsProps {
  /** What each tab holds. A document leaves out a tab that it does not need. */
  panels: Partial<Record<EditorTab, EditorTabPanel>> & {
    content: EditorTabPanel;
  };
  /** A message that belongs to every tab. */
  notice?: ReactNode;
  className?: string;
}

/** The side panel of one document: its tabs, and what each one holds. */
export function EditorTabs(props: EditorTabsProps) {
  const { panels } = props;
  const t = useTranslations("editor.chrome");
  const { store } = useOpenDocument();
  const activeTab = useEditorChromeStore((state) => state.activeTab);
  const tab = panels[activeTab] ? activeTab : "content";
  const tabs = A.filter(TABS, (item) => panels[item.value] !== undefined);
  const setActiveTab = useEditorChromeStore((state) => state.setActiveTab);

  const onTabChange = (next: string) => {
    const { open } = store.getState();
    if (next === "document" && open) preloadPdfExport(open);
    setActiveTab(next as EditorTab);
  };

  return (
    // A grid, so each tab's ScrollArea takes its height from a track: the space
    // left under the tabs and the import notice, whatever the window or the
    // sheet leave it. A panel taller than the window gets scrolled into view by
    // the tour, which drags the tabs out of sight. The tabs are the first row,
    // so they line up with the résumé tabs with and without the notice.
    <Tabs
      value={tab}
      onValueChange={onTabChange}
      className={cn(
        "grid h-full grid-rows-[auto_auto_minmax(0,1fr)] gap-0",
        props.className,
      )}
    >
      <TabsList id="tour-editor-tabs" variant="slide">
        {tabs.map((item) => (
          <TabsTrigger
            key={item.value}
            value={item.value}
            id={"id" in item ? item.id : undefined}
            className={PANEL_TAB}
          >
            {t(item.labelKey)}
          </TabsTrigger>
        ))}
        <TabsIndicator />
      </TabsList>

      {/* The row stays when the notice is empty, so the content keeps the
          last one. */}
      <div>
        {props.notice && <EditorPanelBody>{props.notice}</EditorPanelBody>}
      </div>

      {tabs.map((item) => {
        const panel = panels[item.value];
        if (!panel) return null;
        return (
          <TabsContent key={item.value} value={item.value}>
            <ScrollArea id={item.areaId} className="h-full">
              {panel.heading && <h3 className="sr-only">{panel.heading}</h3>}
              <EditorPanelBody skeleton={panel.skeleton}>
                {panel.body}
              </EditorPanelBody>
            </ScrollArea>
          </TabsContent>
        );
      })}
    </Tabs>
  );
}
