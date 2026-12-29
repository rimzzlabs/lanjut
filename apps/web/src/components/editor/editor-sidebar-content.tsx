import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import {
  Tabs,
  TabsContent,
  TabsIndicator,
  TabsList,
  TabsTrigger,
} from "@lanjut/ui/components/tabs";
import { cn } from "@lanjut/ui/lib/utils";
import { useTranslations } from "use-intl";
import {
  type EditorTab,
  useEditorChromeStore,
  useResumeStore,
} from "@/lib/store";
import { EditorDocumentPanel } from "./editor-document-panel";
import { EditorImportLeftovers } from "./editor-import-leftovers";
import {
  EditorLayoutTemplateList,
  EditorLayoutTemplateSkeleton,
} from "./editor-layout/ed-layout-template-list";
import { EditorPanelBody } from "./editor-panel-body";
import { EditorSectionList } from "./editor-sections/ed-section-list";
import { EditorSectionListSkeleton } from "./editor-sections/ed-section-list-skeleton";
import { EditorStylingPanel } from "./editor-styling/editor-styling-panel";
import { preloadPdfExport } from "./preload-pdf-export";

const TABS = [
  { value: "content", labelKey: "tabContent" },
  { value: "layout", labelKey: "tabLayout" },
  { value: "styling", labelKey: "tabStyling" },
  { value: "document", labelKey: "tabDocument", id: "tour-document-tab" },
];

/**
 * The tabs share the width, each with its label in the middle. A label that is
 * longer than its share takes more room before it is cut.
 */
const PANEL_TAB = "min-w-fit flex-1 px-1";

export function EditorSidebarContent(props: { className?: string }) {
  const t = useTranslations("editor.chrome");
  const tab = useEditorChromeStore((state) => state.activeTab);
  const setActiveTab = useEditorChromeStore((state) => state.setActiveTab);

  const onTabChange = (next: string) => {
    const open = useResumeStore.getState().open;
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
        {TABS.map((item) => (
          <TabsTrigger
            key={item.value}
            value={item.value}
            id={item.id}
            className={PANEL_TAB}
          >
            {t(item.labelKey)}
          </TabsTrigger>
        ))}
        <TabsIndicator />
      </TabsList>

      {/* It belongs to every tab. The row stays when the notice is empty, so
          the content keeps the last one. */}
      <div>
        <EditorPanelBody>
          <EditorImportLeftovers />
        </EditorPanelBody>
      </div>

      <TabsContent value="content">
        <ScrollArea id="tour-editor-sections" className="h-full">
          <h3 className="sr-only">{t("sectionsHeading")}</h3>
          <EditorPanelBody skeleton={<EditorSectionListSkeleton />}>
            <EditorSectionList />
          </EditorPanelBody>
        </ScrollArea>
      </TabsContent>

      <TabsContent value="layout">
        <ScrollArea id="tour-editor-layout" className="h-full">
          <EditorPanelBody skeleton={<EditorLayoutTemplateSkeleton />}>
            <EditorLayoutTemplateList />
          </EditorPanelBody>
        </ScrollArea>
      </TabsContent>

      <TabsContent value="styling">
        <ScrollArea id="tour-editor-styling" className="h-full">
          <EditorPanelBody>
            <EditorStylingPanel />
          </EditorPanelBody>
        </ScrollArea>
      </TabsContent>

      <TabsContent value="document">
        <ScrollArea id="tour-editor-document" className="h-full">
          <EditorPanelBody>
            <EditorDocumentPanel />
          </EditorPanelBody>
        </ScrollArea>
      </TabsContent>
    </Tabs>
  );
}
