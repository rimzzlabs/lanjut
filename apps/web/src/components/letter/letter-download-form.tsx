import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { PlatformResumeDownloadForm } from "@/components/platform/platform-resume-download-form";
import { useLetterExporter } from "@/hooks/use-letter-exporter";
import { LETTER_FORMATS, type LetterFormat } from "./letter-format";

interface LetterDownloadFormProps {
  letter: ResolvedLetter;
  defaultFileName: string;
  autoFocusFileName?: boolean;
  onSaved?: () => void;
}

/** The format and the file name of a letter, and the button that makes it. */
export function LetterDownloadForm(props: LetterDownloadFormProps) {
  const { letter } = props;
  const { runExport, exporting } = useLetterExporter();

  async function onSubmit(format: LetterFormat, fileName: string) {
    const saved = await runExport({ letter, format, fileName });
    if (saved) props.onSaved?.();
  }

  return (
    <PlatformResumeDownloadForm
      defaultFileName={props.defaultFileName}
      formats={LETTER_FORMATS}
      generating={exporting}
      autoFocusFileName={props.autoFocusFileName}
      onSubmit={(format, fileName) =>
        void onSubmit(format as LetterFormat, fileName)
      }
    />
  );
}
