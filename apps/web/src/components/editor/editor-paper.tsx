import type { Resume } from "@lanjut/resume";
import { resolveTemplateId } from "@lanjut/resume/templates";
import { A } from "@mobily/ts-belt";
import { useMemo } from "react";
import { useEditorMode } from "@/hooks/use-editor-mode";
import { isMenuPart } from "@/lib/page-text";
import { heldText, isEntryBlank, withHeldLines } from "@/lib/page-text-print";
import { PagePaper } from "./page-text/page-paper";
import { PageTextFrame } from "./page-text/page-text-frame";
import { usePageEditable } from "./page-text/use-page-editable";
import { usePageText } from "./page-text/use-page-text";
import { ResumeDocument } from "./resume-document";
import type { HeaderView } from "./resume-preview";
import { resumeToPreview } from "./resume-to-preview";

/** Every template leaves an empty job title out, and its placeholder needs the line. */
function withHeldHeadline(header: HeaderView): HeaderView {
  return { ...header, headline: heldText(header.headline) };
}

/** The pages of the open résumé, with texts that the person can edit in place. */
export function EditorPaper(props: { resume: Resume }) {
  const { resume } = props;
  // In the code mode, the text is the only writer.
  const inForms = useEditorMode() === "form";
  const editable = usePageEditable("resume", resume.id) && inForms;
  const text = usePageText({ document: resume, editable });
  const { session, field } = text;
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
    <PagePaper text={text} editable={editable} template={template}>
      <ResumeDocument
        resume={preview}
        template={template}
        BlockFrame={PageTextFrame}
        screenHeader={screenHeader}
        liveBlockId={(session ?? field)?.place.blockId}
      />
    </PagePaper>
  );
}
