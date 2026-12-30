import type { TemplateId } from "@lanjut/resume/templates";
import { A } from "@mobily/ts-belt";
import { createElement } from "react";
import { renderFlow } from "../editor/takumi/render-resume-pdf";
import { resumePdfCss } from "../editor/takumi/takumi-css";
import type { ReadFontFile } from "../editor/takumi/takumi-fonts";
import type { LetterPreview } from "./letter-preview";
import { TakumiLetterFlow } from "./takumi-letter-flow";

// A page break goes between two paragraphs, as on the screen.
const LETTER_CSS = `[data-letter-flow] .letter-body p,
[data-letter-flow] .letter-body li {
  break-inside: avoid;
}`;

interface RenderLetterPdfParams {
  preview: LetterPreview;
  template: TemplateId;
  readFile?: ReadFontFile;
}

/** Renders a cover letter to PDF bytes, from the HTML and CSS of its page. */
export function renderLetterPdf(
  params: RenderLetterPdfParams,
): Promise<Uint8Array> {
  const { preview, template } = params;
  return renderFlow({
    ...params,
    flow: createElement(TakumiLetterFlow, { preview, template }),
    css: A.append(resumePdfCss(preview.colors.rule), LETTER_CSS),
  });
}
