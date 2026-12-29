import type { Resume } from "@lanjut/resume";
import { resolveTemplateId } from "@lanjut/resume/templates";
import { useMemo } from "react";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useIsEditFrozen } from "@/hooks/use-edit-lock";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { MEDIA_XL, useMediaQuery } from "@/hooks/use-media-query";
import { isMenuPart } from "@/lib/page-text";
import { withHeldLines } from "@/lib/page-text-print";
import { PageTextPageContext } from "./page-text/page-text-context";
import { PageTextFrame } from "./page-text/page-text-frame";
import { usePageText } from "./page-text/use-page-text";
import { ResumeDocument } from "./resume-document";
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

/** The pages of the open résumé, with texts that the person can edit in place. */
export function EditorPaper(props: { resume: Resume }) {
  const { resume } = props;
  const editable = usePageEditable(resume.id);
  const text = usePageText({ resume, editable });
  const { session, field, parts } = text;
  // A list needs no held line: its empty value has a control of its own.
  const held =
    session ?? (field && !isMenuPart(field.place.part) ? field : null);
  const address = held?.address;
  const preview = useMemo(
    () => resumeToPreview(address ? withHeldLines(resume, address) : resume),
    [resume, address],
  );
  const template = resolveTemplateId(resume.templateId);

  return (
    <div
      ref={text.paperRef}
      tabIndex={editable ? -1 : undefined}
      data-template={template}
      className="relative outline-none"
      onPointerEnter={editable ? text.prepare : undefined}
      onFocusCapture={editable ? text.prepare : undefined}
    >
      <PageTextPageContext value={text.page}>
        <ResumeDocument
          resume={preview}
          template={template}
          BlockFrame={PageTextFrame}
          liveBlockId={(session ?? field)?.place.blockId}
        />
      </PageTextPageContext>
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
