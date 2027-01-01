import { useCallback, useState } from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";

/**
 * Runs an export and reports whether a file was saved. `save` is a function of
 * a module, so it is the same one on each render.
 */
export function useFileExporter<T>(save: (request: T) => Promise<boolean>) {
  const [exporting, setExporting] = useState(false);
  const t = useTranslations("forms.download");

  const runExport = useCallback(
    async (request: T) => {
      setExporting(true);
      const saved = await save(request).catch(() => false);
      setExporting(false);
      // A save cannot be cancelled, so a failure with no network means a file the export needs is not on this device yet.
      if (!saved && !navigator.onLine) {
        toast.error(t("offlineTitle"), {
          description: t("offlineDescription"),
        });
      }
      return saved;
    },
    [t, save],
  );

  return { runExport, exporting };
}
