import { useTranslations } from "use-intl";
import { LetterDocumentPanel } from "@/components/letter/editor/letter-document-panel";
import { LetterFields } from "@/components/letter/editor/letter-fields";
import { LetterFieldsSkeleton } from "@/components/letter/editor/letter-fields-skeleton";
import { useOpenDocument } from "@/hooks/use-open-document";
import type { EditorTab } from "@/lib/store";
import { EditorDocumentPanel } from "./editor-document-panel";
import { EditorImportLeftovers } from "./editor-import-leftovers";
import {
  EditorLayoutTemplateList,
  EditorLayoutTemplateSkeleton,
} from "./editor-layout/ed-layout-template-list";
import { EditorSectionList } from "./editor-sections/ed-section-list";
import { EditorSectionListSkeleton } from "./editor-sections/ed-section-list-skeleton";
import { EditorStylingPanel } from "./editor-styling/editor-styling-panel";
import { type EditorTabPanel, EditorTabs } from "./editor-tabs";

type OwnPanels = Record<
  Extract<EditorTab, "content" | "document">,
  EditorTabPanel
>;

/** The look belongs to the résumé, and its letters show it, so both edit it here. */
const LOOK_PANELS = {
  layout: {
    body: <EditorLayoutTemplateList />,
    skeleton: <EditorLayoutTemplateSkeleton />,
    ofResume: true,
  },
  styling: { body: <EditorStylingPanel />, ofResume: true },
} as const;

const LETTER_PANELS: OwnPanels = {
  content: { body: <LetterFields />, skeleton: <LetterFieldsSkeleton /> },
  document: { body: <LetterDocumentPanel /> },
};

/**
 * The side panel of the résumé and of its letters. The two have the same tabs,
 * so the panel stays mounted between them.
 */
export function EditorSidebarContent(props: { className?: string }) {
  const t = useTranslations("editor.chrome");
  const { kind } = useOpenDocument();

  const resumePanels: OwnPanels = {
    content: {
      body: <EditorSectionList />,
      skeleton: <EditorSectionListSkeleton />,
      heading: t("sectionsHeading"),
    },
    document: { body: <EditorDocumentPanel /> },
  };
  const own = kind === "letter" ? LETTER_PANELS : resumePanels;

  return (
    <EditorTabs
      className={props.className}
      notice={kind === "resume" && <EditorImportLeftovers />}
      panels={{ ...own, ...LOOK_PANELS }}
    />
  );
}
