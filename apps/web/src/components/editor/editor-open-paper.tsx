import { LetterPaper } from "@/components/letter/editor/letter-paper";
import { useOpenLetter } from "@/hooks/use-open-letter";
import { useResumeStore } from "@/lib/store";
import { EditorPaper } from "./editor-paper";

/**
 * The pages of the open résumé. `useEditorResume` loads it, so this only reads
 * the store.
 */
export function OpenResumePaper() {
  const open = useResumeStore((state) => state.open);

  if (!open) return null;
  return <EditorPaper resume={open} />;
}

/** The pages of the open letter. */
export function OpenLetterPaper(props: { onPages: (pages: number) => void }) {
  const letter = useOpenLetter((open) => open);

  if (!letter) return null;
  return <LetterPaper letter={letter} onPages={props.onPages} />;
}
