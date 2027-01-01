import type { ResumeLanguage } from "@lanjut/resume";
import { pdfCreator } from "@lanjut/resume/pdf-source";
import type { TemplateId } from "@lanjut/resume/templates";
import { A, F } from "@mobily/ts-belt";
import { createElement, type ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { PdfRenderer } from "takumi-pdf";
import { A4 } from "../resume-geometry";
import type { ResumePreview, TypographySlice } from "../resume-preview";
import { resumePdfCss } from "./takumi-css";
import {
  fetchFontFile,
  type ReadFontFile,
  resumeFontLoaders,
} from "./takumi-fonts";
import { TakumiResumeFlow } from "./takumi-resume-flow";

let sharedRenderer: PdfRenderer | null = null;

// One renderer for the session: it keeps registered fonts between exports.
function renderer(): PdfRenderer {
  sharedRenderer ??= new PdfRenderer();
  return sharedRenderer;
}

interface RenderResumePdfParams {
  preview: ResumePreview;
  template: TemplateId;
  readFile?: ReadFontFile;
}

/**
 * Renders the résumé to PDF bytes from the same HTML and CSS as the preview.
 * Runs in the browser; no résumé content leaves the device.
 */
export function renderResumePdf(
  params: RenderResumePdfParams,
): Promise<Uint8Array> {
  const { preview, template } = params;
  return renderFlow({
    ...params,
    flow: createElement(TakumiResumeFlow, { preview, template }),
    css: resumePdfCss(preview.colors.rule),
  });
}

/**
 * takumi-pdf cuts off what goes into a page margin, and a wide list number does.
 * So the left margin is a padding of the flow.
 */
const PAGE_MARGIN = {
  top: A4.marginPx,
  right: A4.marginPx,
  bottom: A4.marginPx,
  left: 0,
};

function withLeftMargin(flow: ReactElement): ReactElement {
  return createElement("div", { style: { paddingLeft: A4.marginPx } }, flow);
}

interface RenderFlowParams {
  /** The document as React draws it, in one flow. */
  flow: ReactElement;
  css: ReadonlyArray<string>;
  preview: TypographySlice;
  template: TemplateId;
  readFile?: ReadFontFile;
}

/** Renders one document, a résumé or a cover letter, to A4 pages. */
export function renderFlow(params: RenderFlowParams): Promise<Uint8Array> {
  const { preview, template, readFile = fetchFontFile } = params;
  return renderer().render(renderToStaticMarkup(withLeftMargin(params.flow)), {
    size: "a4",
    margin: PAGE_MARGIN,
    css: params.css,
    // takumi-pdf takes a mutable font list.
    fonts: F.toMutable(
      resumeFontLoaders({
        fontId: preview.font ?? undefined,
        template,
        language: preview.language,
        readFile,
      }),
    ),
    lang: preview.language,
    // Names the template, so importing this PDF knows its layout.
    metadata: { creator: pdfCreator(template) },
    // A character no font covers shows as a box, as in the preview, rather
    // than failing the whole export.
    uncoveredText: "placeholder",
  });
}

interface WarmUpParams {
  template: TemplateId;
  fontId: string | undefined;
  language: ResumeLanguage;
}

/**
 * Registers the fonts a résumé draws with before its first export, so the
 * click only renders. Loading this module has already compiled the renderer.
 */
export async function warmUpResumePdf(params: WarmUpParams): Promise<void> {
  const fonts = resumeFontLoaders({ ...params, readFile: fetchFontFile });
  await Promise.all(A.map(fonts, (font) => renderer().registerFont(font)));
}
