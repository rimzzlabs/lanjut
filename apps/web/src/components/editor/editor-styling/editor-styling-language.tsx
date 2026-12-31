import { RESUME_LANGUAGES, type ResumeLanguage } from "@lanjut/resume";
import { A, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { SegmentedControl } from "@/components/shared/segmented-control";
import { useResumeStore } from "@/lib/store";

export function EditorStylingLanguage() {
  const language = useResumeStore((state) => state.open?.language);
  const updateOpen = useResumeStore((state) => state.updateOpen);
  const t = useTranslations("editor.layout");
  const tl = useTranslations("language");

  if (!language) return null;

  const items = A.map(RESUME_LANGUAGES, (lang) => ({
    value: lang,
    label: S.toUpperCase(lang),
    ariaLabel: tl(lang),
  }));

  const onChange = (value: string) => {
    updateOpen((resume) => ({ ...resume, language: value as ResumeLanguage }));
  };

  return (
    // The label keeps the width of its longest word, and wraps first. Then the
    // buttons get narrower together, from 36px to 24px each.
    <div className="flex flex-wrap items-center gap-2">
      <span className="grow basis-[min-content] break-keep text-sm text-muted-foreground">
        {t("documentLanguage")}
      </span>
      <SegmentedControl
        aria-label={t("documentLanguage")}
        value={language}
        onValueChange={onChange}
        items={items}
        className="max-w-64.5 grow-9999 basis-43.5 *:min-w-0 *:flex-1 *:px-0"
      />
    </div>
  );
}
