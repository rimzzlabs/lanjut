import { RESUME_LANGUAGES, type ResumeLanguage } from "@lanjut/resume";
import { A, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { SegmentedControl } from "@/components/shared/segmented-control";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { withDocumentLanguage } from "@/lib/page-document";

export function EditorStylingLanguage() {
  const language = useOpenState((state) => state.open?.language);
  const { update } = useOpenDocument();
  const t = useTranslations("editor.layout");
  const tl = useTranslations("language");

  if (!language) return null;

  const items = A.map(RESUME_LANGUAGES, (lang) => ({
    value: lang,
    label: S.toUpperCase(lang),
    ariaLabel: tl(lang),
  }));

  const onChange = (value: string) => {
    update((document) =>
      withDocumentLanguage(document, value as ResumeLanguage),
    );
  };

  return (
    <div className="flex items-center justify-between gap-2">
      <span className="text-sm text-muted-foreground">
        {t("documentLanguage")}
      </span>
      <SegmentedControl
        aria-label={t("documentLanguage")}
        value={language}
        onValueChange={onChange}
        items={items}
      />
    </div>
  );
}
