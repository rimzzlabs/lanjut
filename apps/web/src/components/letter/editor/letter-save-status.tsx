import { SaveStatusProblem } from "@/components/editor/editor-save-status";
import { useLetterStore } from "@/lib/store";
import { useLetterSaveStatusStore } from "@/lib/store/save-status-store";

/** Says plainly when the open letter is not saved, and how to recover. */
export function LetterSaveStatus() {
  const shows = useLetterStore(
    (state) => state.open !== null && state.openStatus !== "missing",
  );
  const status = useLetterSaveStatusStore((state) => state.status);

  if (!shows) return null;
  return <SaveStatusProblem item="letter" status={status} />;
}
