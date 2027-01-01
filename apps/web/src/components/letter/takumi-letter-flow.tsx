import type { TemplateId } from "@lanjut/resume/templates";
import { resumeColorAttributes } from "../editor/resume-colors";
import { resumeScriptAttributes } from "../editor/resume-fonts";
import { TextListMarkersContext } from "../editor/resume-rich-text";
import { LetterBlockView } from "./letter-block-view";
import { buildLetterBlocks } from "./letter-blocks";
import { letterGap } from "./letter-gap";
import type { LetterPreview } from "./letter-preview";
import { letterTypographyStyle } from "./letter-type";

interface TakumiLetterFlowProps {
  preview: LetterPreview;
  template: TemplateId;
}

/** The letter as one flow of the parts that the page draws, for the PDF. */
export function TakumiLetterFlow(props: TakumiLetterFlowProps) {
  const { preview, template } = props;

  return (
    <div
      data-resume-flow
      data-letter-flow
      data-template={template}
      className="font-sans text-foreground"
      style={letterTypographyStyle(preview, template)}
      {...resumeColorAttributes(preview.colors)}
      {...resumeScriptAttributes(preview.language)}
    >
      <TextListMarkersContext value={true}>
        {buildLetterBlocks(preview).map((block, index) => (
          <div
            key={block.kind}
            data-atomic={block.kind !== "body"}
            style={{ marginTop: letterGap(index) }}
          >
            <LetterBlockView block={block} template={template} />
          </div>
        ))}
      </TextListMarkersContext>
    </div>
  );
}
