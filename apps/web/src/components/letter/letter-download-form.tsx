import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { PlatformResumeDownloadForm } from "@/components/platform/platform-resume-download-form";
import { useLetterExporter } from "@/hooks/use-letter-exporter";
import { LETTER_FORMATS, type LetterFormat } from "./letter-format";

interface LetterDownloadFormProps {
  letter: ResolvedLetter;
  defaultFileName: string;
}

/** The format and the file name of a letter, and the button that makes it. */
export function LetterDownloadForm(props: LetterDownloadFormProps) {
  const { letter } = props;
  const { runExport, exporting } = useLetterExporter();

  return (
    <PlatformResumeDownloadForm
      defaultFileName={props.defaultFileName}
      formats={LETTER_FORMATS}
      generating={exporting}
      onSubmit={(format, fileName) =>
        void runExport({ letter, format: format as LetterFormat, fileName })
      }
    />
  );
}
