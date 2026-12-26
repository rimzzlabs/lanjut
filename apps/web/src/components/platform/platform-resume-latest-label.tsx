import { useTranslations } from "use-intl";

/** Marks the résumé edited last, whatever the sort: a dot and a short label. */
export function PlatformResumeLatestLabel() {
  const t = useTranslations("platform.library");

  return (
    <span className="inline-flex shrink-0 items-center gap-1.5 text-xs font-medium text-primary-ink">
      <span aria-hidden className="size-1.5 rounded-full bg-primary" />
      {t("lastEdited")}
    </span>
  );
}
