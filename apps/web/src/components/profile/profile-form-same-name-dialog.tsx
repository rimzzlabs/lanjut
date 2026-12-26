import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@lanjut/ui/components/alert-dialog";
import { useTranslations } from "use-intl";

interface ProfileFormSameNameDialogProps {
  open: boolean;
  name: string;
  onOpenChange: (open: boolean) => void;
  onConfirm: () => void;
}

/** Asks before a profile is saved with the name of another profile. */
export function ProfileFormSameNameDialog(
  props: ProfileFormSameNameDialogProps,
) {
  const t = useTranslations();

  return (
    <AlertDialog open={props.open} onOpenChange={props.onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("profile.sameName.title", { name: props.name })}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {t("profile.sameName.confirm")}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("profile.sameName.change")}</AlertDialogCancel>
          <AlertDialogAction onClick={props.onConfirm}>
            {t("profile.sameName.save")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
