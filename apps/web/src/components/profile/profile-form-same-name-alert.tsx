import {
  Alert,
  AlertDescription,
  AlertTitle,
} from "@lanjut/ui/components/alert";
import { Button } from "@lanjut/ui/components/button";
import { WarningIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";

interface ProfileFormSameNameAlertProps {
  name: string;
  kept: boolean;
  onKeep: () => void;
}

/** Tells the person another profile has this name, and lets them keep it. */
export function ProfileFormSameNameAlert(props: ProfileFormSameNameAlertProps) {
  const t = useTranslations("profile.sameName");

  return (
    <Alert>
      <WarningIcon aria-hidden />
      <AlertTitle>{t("title", { name: props.name })}</AlertTitle>
      <AlertDescription className="flex flex-col items-start gap-3">
        {props.kept ? t("kept") : t("description")}
        {!props.kept && (
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={props.onKeep}
          >
            {t("keep")}
          </Button>
        )}
      </AlertDescription>
    </Alert>
  );
}
