import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { resolveTemplateId, type TemplateId } from "@lanjut/resume/templates";
import { safeFileName, triggerDownload } from "../editor/download-file";
import { runPdfJobInWorker } from "../editor/pdf-worker/pdf-worker-client";
import type { LetterFormat } from "./letter-format";
import type { LetterPreview } from "./letter-preview";
import { letterToPreview } from "./letter-to-preview";

export interface LetterExportRequest {
  letter: ResolvedLetter;
  format: LetterFormat;
  /** Without the file extension. */
  fileName: string;
}

interface LetterFile {
  preview: LetterPreview;
  template: TemplateId;
}

const WRITERS: Record<LetterFormat, (file: LetterFile) => Promise<Blob>> = {
  pdf: async (file) => {
    const bytes = await runPdfJobInWorker("renderLetter", file);
    return new Blob([new Uint8Array(bytes)], { type: "application/pdf" });
  },
  docx: async (file) => {
    const [{ Packer }, { buildLetterDocx }] = await Promise.all([
      import("docx"),
      import("./letter-to-docx"),
    ]);
    return Packer.toBlob(buildLetterDocx(file.preview));
  },
  txt: async (file) => {
    const { letterToText } = await import("./letter-to-text");
    return new Blob([letterToText(file.preview)], {
      type: "text/plain;charset=utf-8",
    });
  },
};

/**
 * Writes the letter as a file on the device. Nothing goes to a server.
 * Resolves false when the file could not be made.
 */
export async function downloadLetter(
  request: LetterExportRequest,
): Promise<boolean> {
  const { letter, format } = request;
  const file = {
    preview: letterToPreview(letter),
    template: resolveTemplateId(letter.templateId),
  };
  const blob = await WRITERS[format](file).catch((error: unknown) => {
    console.error(`The cover letter could not be written as ${format}`, error);
    return null;
  });
  if (!blob) return false;
  return triggerDownload(blob, `${safeFileName(request.fileName)}.${format}`);
}
