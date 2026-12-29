import { useTranslations } from "use-intl";
import { EditorDocumentPanel } from "./editor-document-panel";
import { EditorImportLeftovers } from "./editor-import-leftovers";
import {
  EditorLayoutTemplateList,
  EditorLayoutTemplateSkeleton,
} from "./editor-layout/ed-layout-template-list";
import { EditorSectionList } from "./editor-sections/ed-section-list";
import { EditorSectionListSkeleton } from "./editor-sections/ed-section-list-skeleton";
import { EditorStylingPanel } from "./editor-styling/editor-styling-panel";
import { EditorTabs } from "./editor-tabs";

/** The side panel of the résumé. */
export function EditorSidebarContent(props: { className?: string }) {
  const t = useTranslations("editor.chrome");

  return (
    <EditorTabs
      className={props.className}
      notice={<EditorImportLeftovers />}
      panels={{
        content: {
          body: <EditorSectionList />,
          skeleton: <EditorSectionListSkeleton />,
          heading: t("sectionsHeading"),
        },
        layout: {
          body: <EditorLayoutTemplateList />,
          skeleton: <EditorLayoutTemplateSkeleton />,
        },
        styling: { body: <EditorStylingPanel /> },
        document: { body: <EditorDocumentPanel /> },
      }}
    />
  );
}
