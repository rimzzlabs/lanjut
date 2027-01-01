import { toast } from "sonner";
import { useTranslations } from "use-intl";
import type { LetterExportRequest } from "@/components/letter/download-letter";
import { useFileExporter } from "./use-file-exporter";

async function exportLetter(request: LetterExportRequest): Promise<boolean> {
  const { downloadLetter } = await import(
    "@/components/letter/download-letter"
  );
  return downloadLetter(request);
}

/** Exports a cover letter, and says so when no file was made. */
export function useLetterExporter() {
  const t = useTranslations("letter.panel");
  const { runExport, exporting } = useFileExporter(exportLetter);

  async function run(request: LetterExportRequest): Promise<boolean> {
    const saved = await runExport(request);
    if (!saved && navigator.onLine) toast.error(t("downloadFailed"));
    return saved;
  }

  return { runExport: run, exporting };
}
