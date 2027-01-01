import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { countPlaceholders } from "@lanjut/resume/letter/template-body";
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
import { type ReactNode, useState } from "react";
import { useTranslations } from "use-intl";

interface PlaceholderWarning {
  /** Runs the download, or asks first while the letter has a placeholder. */
  guard: (download: () => void) => void;
  dialog: ReactNode;
}

/** Asks before a letter goes out with a placeholder that nobody filled in. */
export function usePlaceholderWarning(
  letter: ResolvedLetter,
): PlaceholderWarning {
  const [waiting, setWaiting] = useState<{ download: () => void } | null>(null);
  const count = countPlaceholders(letter.body);

  function guard(download: () => void) {
    if (count === 0) download();
    else setWaiting({ download });
  }

  return {
    guard,
    dialog: (
      <PlaceholderDialog
        count={count}
        open={waiting !== null}
        onClose={() => setWaiting(null)}
        onConfirm={() => {
          setWaiting(null);
          waiting?.download();
        }}
      />
    ),
  };
}

interface PlaceholderDialogProps {
  count: number;
  open: boolean;
  onClose: () => void;
  onConfirm: () => void;
}

function PlaceholderDialog(props: PlaceholderDialogProps) {
  const { count } = props;
  const t = useTranslations("letter.placeholders");

  return (
    <AlertDialog
      open={props.open}
      onOpenChange={(open) => {
        if (!open) props.onClose();
      }}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("title", { count })}</AlertDialogTitle>
          <AlertDialogDescription>{t("description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("back")}</AlertDialogCancel>
          <AlertDialogAction onClick={props.onConfirm}>
            {t("download")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
