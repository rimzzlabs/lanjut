import type { TemplateId } from "@lanjut/resume/templates";
import { useMemo } from "react";
import { PageThumbnail } from "../editor/resume-thumbnail";
import { buildLetterBlocks } from "./letter-blocks";
import { LetterParts } from "./letter-parts";
import type { LetterPreview } from "./letter-preview";
import { letterTypographyStyle } from "./letter-type";

/** The first page of a letter, small and inert. */
export function LetterThumbnail(props: {
  letter: LetterPreview;
  template: TemplateId;
}) {
  const { letter, template } = props;
  const blocks = useMemo(() => buildLetterBlocks(letter), [letter]);

  return (
    <PageThumbnail
      look={letter}
      template={template}
      style={letterTypographyStyle(letter, template)}
    >
      <LetterParts blocks={blocks} template={template} />
    </PageThumbnail>
  );
}
