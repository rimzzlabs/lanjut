import type { ResumeExportRequest } from "@/components/editor/download-resume";
import { useFileExporter } from "./use-file-exporter";

async function exportResume(request: ResumeExportRequest): Promise<boolean> {
  const { downloadResume } = await import(
    "@/components/editor/download-resume"
  );
  return downloadResume(request);
}

/**
 * Exports a résumé. The download module is loaded on first use, so the PDF and
 * DOCX libraries stay out of the page bundle until someone exports.
 */
export function useResumeExporter() {
  return useFileExporter(exportResume);
}
