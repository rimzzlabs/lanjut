import type { Resume } from "@lanjut/resume";
import { resolveTemplateId } from "@lanjut/resume/templates";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import { useMemo } from "react";
import { useTranslations } from "use-intl";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useIsEditFrozen } from "@/hooks/use-edit-lock";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { isMenuPart } from "@/lib/page-text";
import { heldText, isEntryBlank, withHeldLines } from "@/lib/page-text-print";
import {
  PAGE_TEXT_HINT_ID,
  PageTextPageContext,
} from "./page-text/page-text-context";
import { PageTextFrame } from "./page-text/page-text-frame";
import { usePageText } from "./page-text/use-page-text";
import { ResumeDocument } from "./resume-document";
import type { HeaderView } from "./resume-preview";
import { resumeToPreview } from "./resume-to-preview";

/**
 * Whether the person can type on the page: the résumé that the address names,
 * beside the side panel, not frozen, and not in the code mode, where the text
 * is the only writer.
 */
function usePageEditable(resumeId: string): boolean {
  const stage = useDocumentStage();
  const mode = useEditorMode();
  const isDesktop = useMediaQuery(MEDIA_XL);
  const frozen = useIsEditFrozen("resume", resumeId);
  return stage === "ready" && mode === "form" && isDesktop === true && !frozen;
}

/** Every template leaves an empty job title out, and its placeholder needs the line. */
function withHeldHeadline(header: HeaderView): HeaderView {
  return { ...header, headline: heldText(header.headline) };
}

/** The pages of the open résumé, with texts that the person can edit in place. */
export function EditorPaper(props: { resume: Resume }) {
  const { resume } = props;
  const t = useTranslations("editor.pageText");
  const editable = usePageEditable(resume.id);
  const text = usePageText({ resume, editable });
  const { session, field, parts } = text;
  // A list needs no held line: its empty value has a control of its own.
  const held =
    session ?? (field && !isMenuPart(field.place.part) ? field : null);
  const address = held?.address;
  const { blanked } = text;
  const preview = useMemo(() => {
    const kept = A.filter(blanked, (item) => isEntryBlank(resume, item));
    const addresses = address ? A.append(kept, address) : kept;
    return resumeToPreview(A.reduce(addresses, resume, withHeldLines));
  }, [resume, address, blanked]);
  const screenHeader = useMemo(
    () => (editable ? withHeldHeadline(preview.header) : undefined),
    [editable, preview.header],
  );
  const template = resolveTemplateId(resume.templateId);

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
        <ResumeDocument
          resume={preview}
          template={template}
          BlockFrame={PageTextFrame}
          screenHeader={screenHeader}
          liveBlockId={(session ?? field)?.place.blockId}
        />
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
