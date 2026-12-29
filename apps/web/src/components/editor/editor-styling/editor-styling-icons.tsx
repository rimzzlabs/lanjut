import { templateHasContactIcons } from "@lanjut/resume/templates";
import { Switch } from "@lanjut/ui/components/switch";
import { useTranslations } from "use-intl";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";

export function EditorStylingIcons() {
  const templateId = useOpenState((state) => state.open?.templateId);
  const showIcons = useOpenState((state) => state.open?.showIcons ?? true);
  const { update } = useOpenDocument();
  const t = useTranslations("editor.layout");

  if (templateId === undefined) return null;

  const hasIcons = templateHasContactIcons(templateId);

  function handleChange(next: boolean) {
    update((document) => ({ ...document, showIcons: next }));
  }

  return (
    <div className="flex items-center justify-between gap-3">
      <span id="document-icons-label" className="text-sm text-muted-foreground">
        {t("documentIcons")}
      </span>
      <Switch
        aria-labelledby="document-icons-label"
        checked={hasIcons && showIcons}
        disabled={!hasIcons}
        onCheckedChange={handleChange}
      />
    </div>
  );
}
