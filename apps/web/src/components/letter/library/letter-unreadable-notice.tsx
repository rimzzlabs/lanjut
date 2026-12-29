import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@lanjut/ui/components/alert";
import { WarningIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useLetterStore } from "@/lib/store";

/** Says that some letters are on the device and this version cannot open them. */
export function LetterUnreadableNotice() {
  const count = useLetterStore((state) => state.unreadableCount);
  const t = useTranslations("letter.library");

  if (count === 0) return null;
  return (
    <Alert>
      <WarningIcon />
      <AlertTitle>{t("unreadableTitle")}</AlertTitle>
      <AlertDescription>
        {t("unreadableDescription", { count })}
      </AlertDescription>
    </Alert>
  );
}
