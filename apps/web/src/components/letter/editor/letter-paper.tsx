import { LETTER_LABELS } from "@lanjut/resume/letter/letter-labels";
import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { resolveTemplateId } from "@lanjut/resume/templates";
import { A } from "@mobily/ts-belt";
import { useMemo } from "react";
import { PagePaper } from "@/components/editor/page-text/page-paper";
import { PageTextFrame } from "@/components/editor/page-text/page-text-frame";
import { usePageEditable } from "@/components/editor/page-text/use-page-editable";
import { usePageText } from "@/components/editor/page-text/use-page-text";
import { ResumeTextMarkContext } from "@/components/editor/resume-rich-text";
import { isMenuPart } from "@/lib/page-text";
import { withHeldLetter } from "@/lib/page-text-print";
import { LetterDocument } from "../letter-document";
import { letterToPreview } from "../letter-to-preview";
import { placeholderText } from "./placeholder-text";

/** The pages of the open letter, with texts that the person can edit in place. */
export function LetterPaper(props: {
  letter: ResolvedLetter;
  onPages: (pages: number) => void;
}) {
  const { letter } = props;
  const editable = usePageEditable(letter.resumeId);
  const text = usePageText({ document: letter, editable });
  const { session, field } = text;
  // A calendar needs no held line: an empty date has a control of its own.
  const held =
    session ?? (field && !isMenuPart(field.place.part) ? field : null);
  const address = held?.address;
  const preview = useMemo(
    () => letterToPreview(address ? withHeldLetter(letter, address) : letter),
    [letter, address],
  );
  const printed = useMemo(() => letterToPreview(letter), [letter]);
  const template = resolveTemplateId(letter.templateId);
  const hints = A.join(LETTER_LABELS[letter.language].hints, "\n\n");

  return (
    <ResumeTextMarkContext value={placeholderText}>
      <PagePaper text={text} editable={editable} template={template}>
        <LetterDocument
          letter={preview}
          printed={printed}
          template={template}
          hints={editable ? hints : undefined}
          Frame={PageTextFrame}
          onPages={props.onPages}
        />
      </PagePaper>
    </ResumeTextMarkContext>
  );
}
