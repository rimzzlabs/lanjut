import { letterFileName } from "@lanjut/resume/letter/create-letter";
import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { useState } from "react";
import { PlatformResumeDownloadForm } from "@/components/platform/platform-resume-download-form";
import { useLetterExporter } from "@/hooks/use-letter-exporter";
import { useResumeDownload } from "@/hooks/use-resume-download";
import { LETTER_FORMATS, type LetterFormat } from "./letter-format";
import { usePlaceholderWarning } from "./use-placeholder-warning";

/** Some browsers drop the first of two downloads that start together. */
const BETWEEN_FILES_MS = 500;

function pause(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, BETWEEN_FILES_MS));
}

/** Makes the letter and its résumé as two files of one format. */
export function LetterPairDownloadForm(props: { letter: ResolvedLetter }) {
  const { letter } = props;
  const { resume, download } = useResumeDownload();
  const { runExport } = useLetterExporter();
  const { guard, dialog } = usePlaceholderWarning(letter);
  const [busy, setBusy] = useState(false);

  if (!resume) return null;
  const letterName = letterFileName(letter);

  async function onSubmit(format: LetterFormat, resumeName: string) {
    setBusy(true);
    const saved = await runExport({ letter, format, fileName: letterName });
    if (saved) {
      await pause();
      await download(format, resumeName);
    }
    setBusy(false);
  }

  return (
    <>
      <PlatformResumeDownloadForm
        key={resume.title}
        defaultFileName={resume.title}
        fileNames={[letterName, resume.title]}
        formats={LETTER_FORMATS}
        generating={busy}
        onSubmit={(format, fileName) =>
          guard(() => void onSubmit(format as LetterFormat, fileName))
        }
      />
      {dialog}
    </>
  );
}
