import { letterFileName } from "@lanjut/resume/letter/create-letter";
import { Spinner } from "@lanjut/ui/components/spinner";
import { useTranslations } from "use-intl";
import {
  ResponsiveDialog,
  ResponsiveDialogContent,
  ResponsiveDialogDescription,
  ResponsiveDialogHeader,
  ResponsiveDialogTitle,
} from "@/components/shared/responsive-dialog";
import { useLetterDocument } from "@/hooks/use-letter-document";
import { LetterDownloadForm } from "../letter-download-form";

interface LetterDownloadDialogProps {
  letter: { id: string; title: string };
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

/** Downloads a saved letter from the list. */
export function LetterDownloadDialog(props: LetterDownloadDialogProps) {
  const { letter, open, onOpenChange } = props;
  const t = useTranslations("forms.download");

  return (
    <ResponsiveDialog open={open} onOpenChange={onOpenChange}>
      <ResponsiveDialogContent className="sm:max-w-sm">
        <ResponsiveDialogHeader>
          <ResponsiveDialogTitle>
            {t("title", { title: letter.title })}
          </ResponsiveDialogTitle>
          <ResponsiveDialogDescription>
            {t("description")}
          </ResponsiveDialogDescription>
        </ResponsiveDialogHeader>
        <StoredLetterDownload
          id={letter.id}
          onSaved={() => onOpenChange(false)}
        />
      </ResponsiveDialogContent>
    </ResponsiveDialog>
  );
}

/** Mounted with the dialog, so each opening reads the letter as it is now. */
function StoredLetterDownload(props: { id: string; onSaved: () => void }) {
  const letter = useLetterDocument(props.id, "");

  if (!letter) return <Spinner className="mx-auto" />;
  return (
    <LetterDownloadForm
      letter={letter}
      defaultFileName={letterFileName(letter)}
      autoFocusFileName
      onSaved={props.onSaved}
    />
  );
}
