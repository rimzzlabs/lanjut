import type { TemplateId } from "@lanjut/resume/templates";
import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { PAGE_TEXT_HINT_ID, PageTextPageContext } from "./page-text-context";
import type { usePageText } from "./use-page-text";

interface PagePaperProps {
  text: ReturnType<typeof usePageText>;
  editable: boolean;
  template: TemplateId;
  /** The pages. */
  children: ReactNode;
}

/** The pages of the open document, with the editor of the text in use beside them. */
export function PagePaper(props: PagePaperProps) {
  const { text, editable, template } = props;
  const t = useTranslations("editor.pageText");
  const { session, field, parts } = text;

  return (
    <div
      ref={text.paperRef}
      tabIndex={editable ? -1 : undefined}
      data-template={template}
      className={cn(
        "relative outline-none",
        editable && "**:data-[slot=resume-page]:cursor-text",
      )}
      {...text.press}
      onPointerEnter={editable ? text.prepare : undefined}
      onFocusCapture={editable ? text.prepare : undefined}
    >
      <PageTextPageContext value={text.page}>
        {props.children}
      </PageTextPageContext>
      {editable && (
        <p id={PAGE_TEXT_HINT_ID} hidden>
          {t("moveHint")}
        </p>
      )}
      {session && parts && (
        <parts.Session
          key={session.sessionId}
          session={session}
          onView={text.setView}
          onEnd={text.end}
          onStep={text.step}
        />
      )}
      {field && parts && (
        <parts.Panel
          key={field.id}
          target={field}
          find={() => text.find(field.id)}
          onEnd={text.closeField}
        />
      )}
    </div>
  );
}
