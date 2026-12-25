import { Button } from "@lanjut/ui/components/button";
import { DownloadSimpleIcon, TrashIcon, XIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";

interface ProfileMenuSelectionBarProps {
  count: number;
  onClear: () => void;
  onExport: () => void;
  onDelete: () => void;
}

/**
 * What the selected profiles can do: clear the selection, export them as one
 * backup file, or delete them.
 */
export function ProfileMenuSelectionBar(props: ProfileMenuSelectionBarProps) {
  const t = useTranslations("profile.select");

  return (
    <div className="flex h-8 items-center gap-1 pl-1">
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("clear")}
        onClick={props.onClear}
      >
        <XIcon />
      </Button>
      <span className="flex-1 text-xs font-medium" aria-live="polite">
        {t("count", { count: props.count })}
      </span>
      <Button variant="ghost" size="sm" onClick={props.onExport}>
        <DownloadSimpleIcon data-icon="inline-start" />
        {t("export")}
      </Button>
      <Button
        variant="ghost"
        size="sm"
        className="text-destructive hover:bg-destructive/10 hover:text-destructive"
        onClick={props.onDelete}
      >
        <TrashIcon data-icon="inline-start" />
        {t("delete")}
      </Button>
    </div>
  );
}
